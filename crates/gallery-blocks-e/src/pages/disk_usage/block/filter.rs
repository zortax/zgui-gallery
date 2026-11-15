use super::kind::Kind;

/// The type filter: what the toolbar's chips pick out.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Filter {
    Video,
    Images,
    Code,
    Archives,
    Caches,
}

impl Filter {
    pub const ALL: [Filter; 5] = [
        Filter::Video,
        Filter::Images,
        Filter::Code,
        Filter::Archives,
        Filter::Caches,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Filter::Video => "video",
            Filter::Images => "images",
            Filter::Code => "code",
            Filter::Archives => "archives",
            Filter::Caches => "caches",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Filter::Video => "Video",
            Filter::Images => "Images",
            Filter::Code => "Code",
            Filter::Archives => "Archives",
            Filter::Caches => "Caches",
        }
    }

    /// The kind whose colour the chip's dot shows.
    pub fn swatch(self) -> Kind {
        match self {
            Filter::Video => Kind::Video,
            Filter::Images => Kind::Image,
            Filter::Code => Kind::Code,
            Filter::Archives => Kind::Archive,
            Filter::Caches => Kind::Cache,
        }
    }

    pub fn from_key(key: &str) -> Option<Filter> {
        Filter::ALL.into_iter().find(|f| f.key() == key)
    }

    /// Build output counts as a cache: both can be thrown away and made again.
    pub fn matches(self, kind: Kind) -> bool {
        match self {
            Filter::Video => kind == Kind::Video,
            Filter::Images => kind == Kind::Image,
            Filter::Code => kind == Kind::Code,
            Filter::Archives => kind == Kind::Archive,
            Filter::Caches => matches!(kind, Kind::Cache | Kind::Build),
        }
    }
}
