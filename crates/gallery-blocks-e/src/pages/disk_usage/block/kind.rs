use gallery_kit::icons::lucide;

/// What a file is, by its type. A folder takes the kind that fills most of it.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Video,
    Image,
    Audio,
    Code,
    Build,
    Archive,
    Cache,
    Document,
    App,
    Other,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Kind::Video,
        Kind::Image,
        Kind::Audio,
        Kind::Code,
        Kind::Build,
        Kind::Archive,
        Kind::Cache,
        Kind::Document,
        Kind::App,
        Kind::Other,
    ];

    /// The name the style sheet colours it by (`data-kind`, `dusage-layer--<key>`).
    pub fn key(self) -> &'static str {
        match self {
            Kind::Video => "video",
            Kind::Image => "image",
            Kind::Audio => "audio",
            Kind::Code => "code",
            Kind::Build => "build",
            Kind::Archive => "archive",
            Kind::Cache => "cache",
            Kind::Document => "document",
            Kind::App => "app",
            Kind::Other => "other",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Video => "Video",
            Kind::Image => "Image",
            Kind::Audio => "Audio",
            Kind::Code => "Source code",
            Kind::Build => "Build output",
            Kind::Archive => "Archive",
            Kind::Cache => "Cache",
            Kind::Document => "Document",
            Kind::App => "App or game",
            Kind::Other => "Other",
        }
    }

    /// What a folder mostly holds, as in "mostly videos".
    pub fn plural(self) -> &'static str {
        match self {
            Kind::Video => "videos",
            Kind::Image => "images",
            Kind::Audio => "audio",
            Kind::Code => "source code",
            Kind::Build => "build output",
            Kind::Archive => "archives",
            Kind::Cache => "caches",
            Kind::Document => "documents",
            Kind::App => "apps and games",
            Kind::Other => "other files",
        }
    }

    pub fn icon(self, folder: bool) -> &'static str {
        if folder {
            return lucide::FOLDER;
        }
        match self {
            Kind::Video => lucide::FILM,
            Kind::Image => lucide::FILE_IMAGE,
            Kind::Audio => lucide::FILE_MUSIC,
            Kind::Code => lucide::FILE_CODE,
            Kind::Build => lucide::FILE_BOX,
            Kind::Archive => lucide::FILE_ARCHIVE,
            Kind::Cache => lucide::LAYERS,
            Kind::Document => lucide::FILE_TEXT,
            Kind::App => lucide::GAMEPAD_2,
            Kind::Other => lucide::FILE,
        }
    }
}
