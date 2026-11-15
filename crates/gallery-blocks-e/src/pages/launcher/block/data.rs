use gallery_kit::icons::lucide;

/// The day and the time the desktop shows when it appears, in seconds since midnight.
pub const DAY: &str = "Sat 17 Oct";
pub const START_TIME: u32 = 14 * 3_600 + 32 * 60;

/// The groups the root search shows its results in, in this order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Suggestions,
    Applications,
    Commands,
    Files,
    Quicklinks,
}

impl Section {
    pub const ALL: [Self; 5] = [
        Self::Suggestions,
        Self::Applications,
        Self::Commands,
        Self::Files,
        Self::Quicklinks,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Suggestions => "Suggestions",
            Self::Applications => "Applications",
            Self::Commands => "Commands",
            Self::Files => "Files",
            Self::Quicklinks => "Quicklinks",
        }
    }
}

/// What sits at the end of a result row: a shortcut in keycaps, or the kind of thing it is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Accessory {
    Keys(&'static [&'static str]),
    Label(&'static str),
}

/// Where a launcher command goes when it runs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// Switches the launcher into a mode of its own.
    Emoji,
    Clipboard,
    /// Flips Do Not Disturb, and says so in the footer.
    DoNotDisturb,
    /// Picks a colour from the screen, which lands in the clipboard history.
    PickColor,
    /// Does its work after the window closes, and says so in a HUD.
    Hud(&'static str),
}

/// The picture a file's preview draws while the real thumbnail is out of reach.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Thumb {
    Document,
    Sheet,
    Photo,
    Mockup,
    Text,
    Code,
}

/// What the preview pane knows about a result, by kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    App {
        description: &'static str,
        category: &'static str,
        version: &'static str,
        opened: &'static str,
    },
    Command {
        description: &'static str,
        extension: &'static str,
        does: Does,
    },
    File {
        kind: &'static str,
        size: &'static str,
        modified: &'static str,
        folder: &'static str,
        thumb: Thumb,
        dimensions: Option<&'static str>,
    },
    Link {
        url: &'static str,
        opens_in: &'static str,
        description: &'static str,
    },
}

/// One thing the root search can find.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub icon: &'static str,
    /// The icon tile's colour. Icons are content, so their colours are their own.
    pub tint: &'static str,
    pub accessory: Accessory,
    /// More words it is found by, without being highlighted.
    pub keywords: &'static [&'static str],
    pub section: Section,
    pub detail: Detail,
}

impl Entry {
    /// What Enter does to it, as the footer and the actions panel say it.
    pub fn verb(&self) -> &'static str {
        match self.detail {
            Detail::App { .. } => "Open Application",
            Detail::Command { .. } => "Run Command",
            Detail::File { .. } => "Open File",
            Detail::Link { .. } => "Open in Browser",
        }
    }
}

const fn app(
    title: &'static str,
    icon: &'static str,
    tint: &'static str,
    keywords: &'static [&'static str],
    detail: (&'static str, &'static str, &'static str, &'static str),
) -> Entry {
    Entry {
        title,
        subtitle: detail.1,
        icon,
        tint,
        accessory: Accessory::Label("Application"),
        keywords,
        section: Section::Applications,
        detail: Detail::App {
            description: detail.0,
            category: detail.1,
            version: detail.2,
            opened: detail.3,
        },
    }
}

const fn command(
    title: &'static str,
    icon: &'static str,
    tint: &'static str,
    accessory: Accessory,
    keywords: &'static [&'static str],
    description: &'static str,
    does: Does,
) -> Entry {
    Entry {
        title,
        subtitle: "System",
        icon,
        tint,
        accessory,
        keywords,
        section: Section::Commands,
        detail: Detail::Command {
            description,
            extension: "System",
            does,
        },
    }
}

/// A file, with its kind, size and when it changed.
const fn file(
    title: &'static str,
    folder: &'static str,
    icon: &'static str,
    tint: &'static str,
    (kind, size, modified): (&'static str, &'static str, &'static str),
    thumb: Thumb,
    dimensions: Option<&'static str>,
) -> Entry {
    Entry {
        title,
        subtitle: folder,
        icon,
        tint,
        accessory: Accessory::Label(modified),
        keywords: &[],
        section: Section::Files,
        detail: Detail::File {
            kind,
            size,
            modified,
            folder,
            thumb,
            dimensions,
        },
    }
}

const fn link(
    title: &'static str,
    icon: &'static str,
    tint: &'static str,
    url: &'static str,
    description: &'static str,
) -> Entry {
    Entry {
        title,
        subtitle: url,
        icon,
        tint,
        accessory: Accessory::Label("Quicklink"),
        keywords: &[],
        section: Section::Quicklinks,
        detail: Detail::Link {
            url,
            opens_in: "Firefox",
            description,
        },
    }
}

/// Everything the root search can find, apart from the answers it works out.
#[rustfmt::skip]
pub const ENTRIES: &[Entry] = &[
    app("Firefox", lucide::GLOBE, "#e8692c", &["browser", "web", "internet"], (
        "Browse the web with a fast, private browser that blocks trackers by default.",
        "Internet", "131.0.2", "Today, 14:05")),
    app("Files", lucide::FOLDER, "#3b82f6", &["nautilus", "finder", "explorer"], (
        "Find and organise the files on this computer, on servers and in the cloud.",
        "Utilities", "47.1", "Today, 13:48")),
    app("Terminal", lucide::SQUARE_TERMINAL, "#30343c", &["console", "shell", "bash"], (
        "Run commands in a shell, with tabs, profiles and a scrollback you can search.",
        "Development", "3.54.2", "Today, 14:21")),
    app("Visual Studio Code", lucide::CODE, "#1f7ad6", &["editor", "ide", "vscode"], (
        "Edit code with IntelliSense, debugging, Git built in and thousands of extensions.",
        "Development", "1.95.1", "Today, 14:30")),
    app("Inkscape", lucide::PEN_TOOL, "#7c3aed", &["vector", "svg", "drawing"], (
        "Draw vector graphics: illustrations, icons, diagrams and print-ready SVG.",
        "Graphics", "1.4", "Thursday")),
    app("GIMP", lucide::BRUSH, "#8a6a45", &["photo", "image", "paint"], (
        "Retouch photos, compose images and paint, with layers, masks and filters.",
        "Graphics", "3.0.0", "Yesterday")),
    app("Blender", lucide::BOX, "#f08a24", &["3d", "render", "model"], (
        "Model, sculpt, animate and render in 3D, with a full video editor on the side.",
        "Graphics", "4.2.3", "Last week")),
    app("Thunderbird", lucide::MAIL, "#2f6fde", &["email", "mail", "inbox"], (
        "Read and write email across several accounts, with a calendar and contacts.",
        "Office", "128.4.0", "Today, 09:02")),
    app("Calendar", lucide::CALENDAR, "#e5484d", &["events", "schedule", "agenda"], (
        "See your week at a glance and plan events with everyone's calendars side by side.",
        "Office", "47.0", "Today, 08:55")),
    app("Amberol", lucide::MUSIC, "#f59e0b", &["music", "player", "audio"], (
        "Play music from your library, with nothing in the way between you and the songs.",
        "Audio & Video", "2024.2", "Today, 12:10")),
    app("Notes", lucide::NOTEBOOK_PEN, "#d4a017", &["markdown", "writing", "text"], (
        "Write notes in Markdown and keep them in folders, with links between them.",
        "Office", "6.2", "Today, 11:37")),
    app("LibreOffice Calc", lucide::FILE_SPREADSHEET, "#16a34a", &["spreadsheet", "excel"], (
        "Work with spreadsheets: formulas, pivot tables, charts and every common format.",
        "Office", "24.8.2", "Monday")),
    app("System Monitor", lucide::ACTIVITY, "#10b981", &["processes", "cpu", "task manager"], (
        "Watch processes, resources and file systems, and stop what is misbehaving.",
        "System", "47.0", "Yesterday")),
    app("Settings", lucide::SETTINGS, "#6b7280", &["preferences", "control panel"], (
        "Change how this computer works: displays, sound, network, power and privacy.",
        "System", "47.1", "Tuesday")),
    command("Search Emoji", lucide::SMILE, "#f2b705", Accessory::Keys(&["Super", "."]),
        &["emoji", "symbols", "kaomoji"],
        "Find an emoji by its name and paste it into the app in front. Typing a colon in the \
         search does the same.",
        Does::Emoji),
    command("Clipboard History", lucide::CLIPBOARD_LIST, "#64748b", Accessory::Keys(&["Super", "V"]),
        &["paste", "copy", "history"],
        "Everything you copied in the last week, text, links, colours and images, ready to \
         paste again.",
        Does::Clipboard),
    command("Color Picker", lucide::PIPETTE, "#ec4899", Accessory::Label("Command"),
        &["eyedropper", "colour", "hex"],
        "Pick a colour from anywhere on the screen. Its hex code goes into the clipboard \
         history.",
        Does::PickColor),
    command("Toggle Do Not Disturb", lucide::BELL_OFF, "#8b5cf6", Accessory::Label("Command"),
        &["dnd", "focus", "notifications"],
        "Silence notification banners and sounds until you turn it off again.",
        Does::DoNotDisturb),
    command("Lock Screen", lucide::LOCK, "#475569", Accessory::Keys(&["Super", "L"]),
        &["lock", "away"],
        "Lock this computer straight away. Your apps keep running.",
        Does::Hud("Locking the screen")),
    command("Left Half", lucide::LAYOUT_PANEL_LEFT, "#0ea5e9", Accessory::Keys(&["Super", "←"]),
        &["window", "tile", "snap"],
        "Move the window in front to the left half of the screen.",
        Does::Hud("Moved Firefox to the left half")),
    command("Maximize Window", lucide::APP_WINDOW, "#0284c7", Accessory::Keys(&["Super", "↑"]),
        &["window", "fullscreen", "zoom"],
        "Make the window in front fill the screen, leaving the panel in view.",
        Does::Hud("Maximized Firefox")),
    command("Empty Trash", lucide::TRASH_2, "#ef4444", Accessory::Label("Command"),
        &["delete", "bin", "clean"],
        "Delete everything in the Trash for good. 214 items, 1.4 GB.",
        Does::Hud("Emptied the Trash · 1.4 GB freed")),
    command("Sleep", lucide::MOON, "#334155", Accessory::Label("Command"),
        &["suspend", "power"],
        "Put this computer to sleep. It wakes where you left it.",
        Does::Hud("Going to sleep")),
    file("Q4 Roadmap.pdf", "~/Documents/Planning", lucide::FILE_TEXT, "#dc2626",
        ("PDF Document", "2.4 MB", "Today, 09:12"), Thumb::Document, None),
    file("Invoice 2026-09.pdf", "~/Documents/Finance", lucide::FILE_TEXT, "#dc2626",
        ("PDF Document", "184 KB", "Yesterday"), Thumb::Document, None),
    file("Budget 2027.ods", "~/Documents/Finance", lucide::FILE_SPREADSHEET, "#16a34a",
        ("Spreadsheet", "96 KB", "Monday"), Thumb::Sheet, None),
    file("Fjord at Dusk.jpg", "~/Pictures/Norway", lucide::IMAGE, "#0d9488",
        ("JPEG Image", "4.1 MB", "12 Sep"), Thumb::Photo, Some("6000 × 4000")),
    file("launcher-mockup.png", "~/Design/Desktop", lucide::IMAGE, "#7c3aed",
        ("PNG Image", "1.2 MB", "Today, 11:20"), Thumb::Mockup, Some("2880 × 1800")),
    file("release-notes.md", "~/Projects/zgui", lucide::FILE_TEXT, "#475569",
        ("Markdown", "12 KB", "Today, 13:02"), Thumb::Text, None),
    file("Cargo.toml", "~/Projects/zgui", lucide::FILE_CODE, "#b45309",
        ("TOML", "3 KB", "Today, 14:28"), Thumb::Code, None),
    link("Search Crates", lucide::PACKAGE, "#c2410c", "crates.io/search?q={query}",
        "Search the Rust package registry for whatever you type after it."),
    link("Rust Standard Library", lucide::BOOK_OPEN, "#b45309", "doc.rust-lang.org/std",
        "The documentation of std, with search over every item."),
    link("Review Requests", lucide::GIT_PULL_REQUEST, "#16a34a", "github.com/pulls/review-requested",
        "Pull requests that are waiting for your review."),
    link("Translate", lucide::LANGUAGES, "#2563eb", "translate.example.org/?sl=auto&tl=en",
        "Translate whatever you type after it into English."),
    link("Directions Home", lucide::MAP, "#059669", "maps.example.org/dir/here/Storgata+14",
        "Directions from where you are to Storgata 14, Oslo."),
];

/// What the root search suggests before anything is typed, by index into [`ENTRIES`].
pub const SUGGESTIONS: &[usize] = &[3, 14, 15, 23, 0];

/// What the clipboard holds.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ClipKind {
    Text,
    Link,
    Image,
    Color,
}

impl ClipKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Link => "Link",
            Self::Image => "Image",
            Self::Color => "Color",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Text => lucide::TYPE,
            Self::Link => lucide::LINK,
            Self::Image => lucide::IMAGE,
            Self::Color => lucide::PALETTE,
        }
    }
}

/// One entry in the clipboard history, as it starts out.
#[derive(Copy, Clone, Debug)]
pub struct ClipSeed {
    pub kind: ClipKind,
    /// The text, the link, the image's file name, or the colour's hex code.
    pub content: &'static str,
    /// A link's page title, or an image's size in pixels.
    pub caption: &'static str,
    pub source: &'static str,
    /// How long ago it was copied, in minutes.
    pub age: u32,
    pub pinned: bool,
}

const fn clip(
    kind: ClipKind,
    content: &'static str,
    caption: &'static str,
    source: &'static str,
    age: u32,
    pinned: bool,
) -> ClipSeed {
    ClipSeed {
        kind,
        content,
        caption,
        source,
        age,
        pinned,
    }
}

#[rustfmt::skip]
pub const CLIPS: &[ClipSeed] = &[
    clip(ClipKind::Text, "Storgata 14, 0184 Oslo, Norway", "", "Thunderbird", 4_300, true),
    clip(ClipKind::Color, "#7C5CFF", "", "Inkscape", 2_900, true),
    clip(ClipKind::Text, "cargo run --release -p gallery-blocks-e --example shots", "", "Terminal", 2, false),
    clip(ClipKind::Link, "https://github.com/zgui-rs/zgui/pull/1284",
        "Overlay: keep anchored surfaces inside the window", "Firefox", 6, false),
    clip(ClipKind::Image, "Screenshot 2026-10-17 14.02.png", "2880 × 1800", "Screenshot", 31, false),
    clip(ClipKind::Color, "#F2994A", "", "GIMP", 48, false),
    clip(ClipKind::Text,
        "Thanks Jonas, the fix is on staging now. Can you take a look before four? The \
         overlay placement was off by the panel's height on HiDPI screens.",
        "", "Thunderbird", 64, false),
    clip(ClipKind::Link, "https://doc.rust-lang.org/std/cell/struct.RefCell.html",
        "RefCell in std::cell - Rust", "Firefox", 125, false),
    clip(ClipKind::Text, "SELECT id, title FROM notes WHERE pinned = 1 ORDER BY updated_at DESC;",
        "", "Text Editor", 1_510, false),
    clip(ClipKind::Image, "IMG_4821.jpg", "4032 × 3024", "Files", 1_650, false),
    clip(ClipKind::Color, "#0F766E", "", "Inkscape", 1_720, false),
    clip(ClipKind::Text, "SK 4421 · Oslo → Bergen · Gate C7 · boarding 18:10", "", "Thunderbird", 2_200, false),
];
