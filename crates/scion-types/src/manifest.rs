//! Snapshot manifests: the set of tree and blob ids reachable from a
//! changeset's root tree, stored under `snapshots/{repo}/{changeset}.manifest`.
//! A manifest is a list of ids, never an archive: a node seeds its object
//! cache by fetching the ids it names.

use std::collections::BTreeSet;

use crate::{BlobId, ChangesetId, TreeId};

/// Every tree (the root included) and blob reachable from `changeset`'s root
/// tree, each once, in byte order of the id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub changeset: ChangesetId,
    pub trees: BTreeSet<TreeId>,
    pub blobs: BTreeSet<BlobId>,
}
