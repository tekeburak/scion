//! The disk tier: trees and blobs as content-addressed files under one
//! directory, within a byte budget evicted by least-recent use.
//!
//! Layout: `blobs/{id}` and `trees/{hex(repo)}/{id}`, ids in hex; a tree is
//! kept per repository as the server scopes it. A file is written to
//! `tmp/` and renamed into place, so a reader sees a whole file or none. A
//! file is hashed against its id on every read; one that does not match (a
//! torn write after a crash, a bad disk) is deleted and counts as a miss.
//! Deleting a file deletes nothing upstream.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use bytes::Bytes;
use moka::notification::RemovalCause;
use moka::policy::EvictionPolicy;
use scion_types::{BlobId, Decode, Manifest, Tree, TreeId};

use crate::Key;

/// Names of files being written, unique within the process.
static NEXT_TMP: AtomicU64 = AtomicU64::new(0);

/// Whether `bytes` are what `key` names.
pub(crate) fn verified(key: &Key, bytes: &[u8]) -> bool {
    match key {
        Key::Tree(_, id) => Tree::decode(bytes).is_ok_and(|t| t.id() == *id),
        Key::Blob(id) => BlobId::hash(bytes) == *id,
        Key::Manifest(_, cs) => Manifest::decode(bytes).is_ok_and(|m| m.changeset == *cs),
    }
}

/// Where `key` is kept under `dir`; manifests are kept in memory only.
fn file(dir: &Path, key: &Key) -> Option<PathBuf> {
    match key {
        Key::Blob(id) => Some(dir.join("blobs").join(id.to_hex())),
        Key::Tree(repo, id) => Some(
            dir.join("trees")
                .join(hex::encode(repo.as_bytes()))
                .join(id.to_hex()),
        ),
        Key::Manifest(..) => None,
    }
}

/// The disk tier of one cache.
#[derive(Debug, Clone)]
pub(crate) struct Disk {
    dir: Arc<Path>,
    /// The files on disk and their sizes, by recency of use. An entry that
    /// leaves the index for any reason but replacement takes its file along.
    index: moka::sync::Cache<Key, u32>,
}

impl Disk {
    /// The tier in `dir` within `budget` bytes, indexing the files an
    /// earlier run left (least recently written first) and dropping its
    /// unfinished writes.
    pub(crate) fn open(dir: &Path, budget: u64) -> io::Result<Self> {
        let dir: Arc<Path> = dir.into();
        let tmp = dir.join("tmp");
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp)?;
        }
        for sub in ["tmp", "blobs", "trees"] {
            std::fs::create_dir_all(dir.join(sub))?;
        }
        let owner = dir.clone();
        let index = moka::sync::Cache::builder()
            .max_capacity(budget)
            .weigher(|_, size: &u32| *size)
            .eviction_policy(EvictionPolicy::lru())
            .eviction_listener(move |key: Arc<Key>, _, cause| {
                if cause != RemovalCause::Replaced
                    && let Some(path) = file(&owner, &key)
                {
                    let _ = std::fs::remove_file(path);
                }
            })
            .build();
        let disk = Self { dir, index };
        let mut found = Vec::new();
        disk.scan(&mut found)?;
        found.sort_by_key(|(when, ..)| *when);
        for (_, key, size) in found {
            disk.index.insert(key, size);
        }
        Ok(disk)
    }

    /// Every kept file: when it was written, its key and size.
    fn scan(&self, found: &mut Vec<(SystemTime, Key, u32)>) -> io::Result<()> {
        let mut add = |path: PathBuf, key: Key| -> io::Result<()> {
            let meta = std::fs::metadata(&path)?;
            let size = u32::try_from(meta.len()).unwrap_or(u32::MAX);
            found.push((meta.modified()?, key, size));
            Ok(())
        };
        for f in std::fs::read_dir(self.dir.join("blobs"))? {
            let f = f?;
            if let Some(id) = f.file_name().to_str().and_then(|n| n.parse().ok()) {
                add(f.path(), Key::Blob(id))?;
            }
        }
        for r in std::fs::read_dir(self.dir.join("trees"))? {
            let r = r?;
            let Some(repo) = r
                .file_name()
                .to_str()
                .and_then(|n| hex::decode(n).ok())
                .and_then(|b| String::from_utf8(b).ok())
            else {
                continue;
            };
            let repo: Arc<str> = repo.into();
            for f in std::fs::read_dir(r.path())? {
                let f = f?;
                if let Some(id) = f
                    .file_name()
                    .to_str()
                    .and_then(|n| n.parse::<TreeId>().ok())
                {
                    add(f.path(), Key::Tree(repo.clone(), id))?;
                }
            }
        }
        Ok(())
    }

    /// The bytes kept for `key`, if a file holds exactly them.
    pub(crate) async fn read(&self, key: &Key) -> Option<Bytes> {
        // Also marks the file as used.
        self.index.get(key)?;
        let path = file(&self.dir, key)?;
        match tokio::fs::read(&path).await {
            Ok(bytes) if verified(key, &bytes) => Some(Bytes::from(bytes)),
            // Gone or wrong: dropping the entry deletes the file.
            _ => {
                self.index.invalidate(key);
                None
            }
        }
    }

    /// Keep each of `items` (already checked against their keys) that has
    /// a place on disk. A crash mid-write leaves a file in `tmp/` at worst.
    pub(crate) fn write(&self, items: &[(Key, Bytes)]) -> io::Result<()> {
        for (key, bytes) in items {
            let Some(path) = file(&self.dir, key) else {
                continue;
            };
            if self.index.contains_key(key) {
                continue;
            }
            let tmp = self.dir.join("tmp").join(format!(
                "{}-{}",
                std::process::id(),
                NEXT_TMP.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::write(&tmp, bytes)?;
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&tmp, &path)?;
            let size = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
            self.index.insert(key.clone(), size);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(data: &'static [u8]) -> (Key, Bytes) {
        (Key::Blob(BlobId::hash(data)), Bytes::from_static(data))
    }

    #[tokio::test]
    async fn a_reopened_tier_keeps_its_files_and_evicts_the_least_recent() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b, c) = (blob(b"aaaaaa"), blob(b"bbbbbb"), blob(b"cccccc"));
        let disk = Disk::open(dir.path(), 14).unwrap();
        disk.write(&[a.clone(), b.clone()]).unwrap();
        disk.index.run_pending_tasks();
        // `a` is used after `b`, so `b` is the least recent.
        assert_eq!(disk.read(&a.0).await, Some(a.1.clone()));
        disk.index.run_pending_tasks();
        disk.write(std::slice::from_ref(&c)).unwrap();
        disk.index.run_pending_tasks();
        assert_eq!(disk.read(&b.0).await, None);
        assert!(!file(dir.path(), &b.0).unwrap().exists());

        let reopened = Disk::open(dir.path(), 14).unwrap();
        assert_eq!(reopened.read(&a.0).await, Some(a.1));
        assert_eq!(reopened.read(&c.0).await, Some(c.1));
    }

    #[tokio::test]
    async fn a_file_that_is_not_its_id_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let a = blob(b"aaaaaa");
        let tree = Tree::default();
        let t = (
            Key::Tree("mono".into(), tree.id()),
            Bytes::from(scion_types::Encode::encode_to_vec(&tree)),
        );
        let disk = Disk::open(dir.path(), 1 << 20).unwrap();
        disk.write(&[a.clone(), t.clone()]).unwrap();
        assert_eq!(disk.read(&t.0).await, Some(t.1));
        let path = file(dir.path(), &a.0).unwrap();
        std::fs::write(&path, b"aaaaab").unwrap();
        assert_eq!(disk.read(&a.0).await, None);
        disk.index.run_pending_tasks();
        assert!(!path.exists());
        // The same tree under another repository is not there.
        let other = Key::Tree("other".into(), tree.id());
        assert_eq!(disk.read(&other).await, None);
    }
}
