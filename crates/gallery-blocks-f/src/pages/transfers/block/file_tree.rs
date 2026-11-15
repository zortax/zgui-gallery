use gallery_kit::icons::lucide;

use super::spec::Spec;

/// One line of the Files tab: a folder, or a file with its index in the transfer.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Entry {
    /// The transfer it belongs to and its path, which together name it.
    pub transfer: u32,
    pub path: String,
    pub depth: usize,
    pub file: Option<usize>,
}

impl Entry {
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// Whether this entry lies inside the folder at `folder`.
    pub fn inside(&self, folder: &str) -> bool {
        self.path.len() > folder.len()
            && self.path.starts_with(folder)
            && self.path.as_bytes()[folder.len()] == b'/'
    }

    /// Whether this entry is a folder that holds the file at `path`.
    pub fn holds(&self, path: &str) -> bool {
        path.len() > self.path.len()
            && path.starts_with(&self.path)
            && path.as_bytes()[self.path.len()] == b'/'
    }
}

/// A transfer's files as a tree, folders first at each level, in the order a file manager
/// would list them.
pub fn entries(spec: &Spec) -> Vec<Entry> {
    let mut paths: Vec<(String, Option<usize>)> = Vec::new();
    for (i, file) in spec.files.iter().enumerate() {
        let parts: Vec<&str> = file.path.split('/').collect();
        let mut folder = String::new();
        for part in &parts[..parts.len() - 1] {
            if !folder.is_empty() {
                folder.push('/');
            }
            folder.push_str(part);
            if !paths.iter().any(|(p, _)| *p == folder) {
                paths.push((folder.clone(), None));
            }
        }
        paths.push((file.path.clone(), Some(i)));
    }
    // Folders before files at each level, each kind by name.
    paths.sort_by(|(a, fa), (b, fb)| {
        let (pa, pb): (Vec<&str>, Vec<&str>) = (a.split('/').collect(), b.split('/').collect());
        for (i, (x, y)) in pa.iter().zip(&pb).enumerate() {
            if x != y {
                let a_dir = i + 1 < pa.len() || fa.is_none();
                let b_dir = i + 1 < pb.len() || fb.is_none();
                return b_dir
                    .cmp(&a_dir)
                    .then(x.to_lowercase().cmp(&y.to_lowercase()));
            }
        }
        pa.len().cmp(&pb.len())
    });
    paths
        .into_iter()
        .map(|(path, file)| Entry {
            transfer: spec.id,
            depth: path.matches('/').count(),
            path,
            file,
        })
        .collect()
}

/// An icon for a file, by its extension.
pub fn file_icon(name: &str) -> &'static str {
    let name = name.to_lowercase();
    let ends = |exts: &[&str]| exts.iter().any(|e| name.ends_with(e));
    if ends(&[".iso", ".img"]) {
        lucide::DISC_3
    } else if ends(&[".mp4", ".mkv", ".webm"]) {
        lucide::FILE_VIDEO_CAMERA
    } else if ends(&[".mp3", ".opus", ".ogg"]) {
        lucide::FILE_MUSIC
    } else if ends(&[".jpg", ".png"]) {
        lucide::FILE_IMAGE
    } else if ends(&[".zip", ".xz", ".bz2", ".gz", ".pbf"]) {
        lucide::FILE_ARCHIVE
    } else {
        lucide::FILE_TEXT
    }
}
