use super::kind::Kind;

/// A node's index in its tree. The root is 0, and the nodes are in depth-first order with
/// every folder's entries sorted by name, the order a scanner walks the disk in. So a parent
/// always comes before its children, and a subtree is one run of indices.
pub type Id = u32;

/// A file or a folder.
#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub parent: Option<Id>,
    pub children: Vec<Id>,
    pub folder: bool,
    /// A file's own size, in bytes. Zero for a folder, whose size is its contents'.
    pub bytes: u64,
    /// How many files this entry stands for: one for a file, many for an entry that gathers
    /// a folder's smaller files the way a disk map does, none for a folder.
    pub files: u32,
    pub kind: Kind,
    /// The index one past this node's subtree.
    pub end: Id,
}

/// A scanned disk, or as much of it as one volume holds.
#[derive(Debug)]
pub struct Tree {
    pub nodes: Vec<Node>,
    /// Where the root is mounted, which every path starts with.
    pub mount: &'static str,
}

impl Tree {
    pub fn node(&self, id: Id) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether `id` is `ancestor` or inside it.
    pub fn within(&self, id: Id, ancestor: Id) -> bool {
        id >= ancestor && id < self.node(ancestor).end
    }

    /// The folders from the root down to `id`, both included.
    pub fn trail(&self, id: Id) -> Vec<Id> {
        let mut trail = vec![id];
        let mut at = id;
        while let Some(parent) = self.node(at).parent {
            trail.push(parent);
            at = parent;
        }
        trail.reverse();
        trail
    }

    /// The full path of `id`, with the mount point in front.
    pub fn path(&self, id: Id) -> String {
        let mut path = self.mount.to_owned();
        for step in self.trail(id).into_iter().skip(1) {
            path.push('/');
            path.push_str(&self.node(step).name);
        }
        path
    }
}

/// How much of a tree is counted: the nodes scanned so far, without the deleted ones.
#[derive(Clone, Debug, PartialEq)]
pub struct Sizes {
    pub bytes: Vec<u64>,
    pub files: Vec<u32>,
}

impl Sizes {
    /// Adds up every folder in one pass from the back: children come after their parent, so
    /// each node is complete before it is added to its parent.
    ///
    /// `scanned` is how many nodes the scan has reached. `deleted` lists entries that were
    /// removed, with everything inside them.
    pub fn count(tree: &Tree, scanned: usize, deleted: &[Id]) -> Self {
        let n = tree.len();
        let mut gone = vec![false; n];
        for &id in deleted {
            let node = tree.node(id);
            gone[id as usize..node.end as usize].fill(true);
        }
        let mut bytes = vec![0u64; n];
        let mut files = vec![0u32; n];
        for i in (0..n.min(scanned)).rev() {
            if gone[i] {
                continue;
            }
            let node = &tree.nodes[i];
            if !node.folder {
                bytes[i] = node.bytes;
                files[i] = node.files;
            }
            if let Some(parent) = node.parent {
                bytes[parent as usize] += bytes[i];
                files[parent as usize] += files[i];
            }
        }
        Self { bytes, files }
    }

    pub fn bytes(&self, id: Id) -> u64 {
        self.bytes[id as usize]
    }

    pub fn files(&self, id: Id) -> u32 {
        self.files[id as usize]
    }
}
