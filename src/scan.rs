//! Parallel recursive directory scanning into a flat arena tree.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use rayon::prelude::*;

/// A single node in the arena tree. Files store their own disk usage; directories
/// store the aggregated usage of their entire subtree.
pub struct Node {
    pub name: OsString,
    pub size: u64,
    pub is_dir: bool,
    pub parent: Option<usize>,
    /// Child node ids, sorted by `size` descending (largest first).
    pub children: Vec<usize>,
}

/// The full scanned tree. `nodes[root]` is the scanned directory.
pub struct Tree {
    pub nodes: Vec<Node>,
    pub root: usize,
    pub root_path: PathBuf,
}

impl Tree {
    /// Reconstruct the absolute filesystem path of a node by walking parent links.
    pub fn path_of(&self, idx: usize) -> PathBuf {
        let mut parts = Vec::new();
        let mut cur = Some(idx);
        while let Some(i) = cur {
            parts.push(self.nodes[i].name.clone());
            cur = self.nodes[i].parent;
        }
        // `parts` runs from `idx` up to the root; reverse so the root is first.
        parts.reverse();
        // `root_path` already contains the root's own name, so skip parts[0].
        let mut p = self.root_path.clone();
        for part in parts.iter().skip(1) {
            p.push(part);
        }
        p
    }
}

/// Live progress counters shared between the scan thread and the UI.
pub struct Progress {
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    pub done: AtomicBool,
}

impl Progress {
    pub fn new() -> Self {
        Progress {
            files: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            done: AtomicBool::new(false),
        }
    }
}

/// Temporary recursive tree produced by the parallel walk before flattening.
struct ScanNode {
    name: OsString,
    size: u64,
    is_dir: bool,
    children: Vec<ScanNode>,
}

/// Scan a directory's immediate entries in parallel, recursing into subdirectories.
/// Symlinks are not followed (counted only by their own small size), which avoids
/// cycles and double counting. Unreadable entries are skipped.
fn scan_dir(path: &Path, progress: &Progress) -> Vec<ScanNode> {
    let entries: Vec<fs::DirEntry> = match fs::read_dir(path) {
        Ok(rd) => rd.filter_map(|e| e.ok()).collect(),
        Err(_) => return Vec::new(),
    };

    entries
        .par_iter()
        .filter_map(|entry| {
            let file_type = entry.file_type().ok()?;
            let name = entry.file_name();

            if file_type.is_dir() {
                let child_path = entry.path();
                let children = scan_dir(&child_path, progress);
                let size = children.iter().map(|c| c.size).sum();
                Some(ScanNode {
                    name,
                    size,
                    is_dir: true,
                    children,
                })
            } else {
                // Regular file or symlink. `DirEntry::metadata` does not follow
                // symlinks, so we count the link's own (tiny) size, not its target.
                let size = entry.metadata().map(|m| m.blocks() * 512).unwrap_or(0);
                progress.files.fetch_add(1, Ordering::Relaxed);
                progress.bytes.fetch_add(size, Ordering::Relaxed);
                Some(ScanNode {
                    name,
                    size,
                    is_dir: false,
                    children: Vec::new(),
                })
            }
        })
        .collect()
}

/// Flatten the recursive `ScanNode` tree into the arena, sorting each directory's
/// children by size descending. Returns the new node's arena index.
fn flatten(node: ScanNode, parent: Option<usize>, nodes: &mut Vec<Node>) -> usize {
    let idx = nodes.len();
    nodes.push(Node {
        name: node.name,
        size: node.size,
        is_dir: node.is_dir,
        parent,
        children: Vec::new(),
    });

    let mut children = node.children;
    children.sort_by(|a, b| b.size.cmp(&a.size));

    let mut child_ids = Vec::with_capacity(children.len());
    for child in children {
        child_ids.push(flatten(child, Some(idx), nodes));
    }
    nodes[idx].children = child_ids;
    idx
}

/// Scan `root_path` and build the full tree. Sets `progress.done` when finished.
pub fn scan(root_path: &Path, progress: &Progress) -> Tree {
    let root_name = root_path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_else(|| root_path.as_os_str().to_os_string());

    let children = scan_dir(root_path, progress);
    let size = children.iter().map(|c| c.size).sum();
    let root_scan = ScanNode {
        name: root_name,
        size,
        is_dir: true,
        children,
    };

    let mut nodes = Vec::new();
    let root = flatten(root_scan, None, &mut nodes);

    progress.done.store(true, Ordering::Relaxed);
    Tree {
        nodes,
        root,
        root_path: root_path.to_path_buf(),
    }
}
