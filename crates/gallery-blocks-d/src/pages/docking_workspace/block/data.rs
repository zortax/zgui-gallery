//! The project the workspace has open: `harbor-run`, the title screen of a small 2D game in a
//! made-up engine called Lumen. Everything here is static; `studio.rs` holds what changes.

use gallery_kit::icons::lucide;

use super::panel::PanelId;

pub const PROJECT: &str = "harbor-run";
pub const BRANCH: &str = "feature/title-screen";
pub const ENGINE: &str = "Lumen 0.14.2";

/// One entry of the project tree. Entries are listed parents first, in display order.
pub struct FileEntry {
    pub id: u32,
    pub parent: Option<u32>,
    pub name: &'static str,
    pub icon: &'static str,
    /// The document panel the file opens in, for the two files that have one.
    pub opens: Option<PanelId>,
}

const fn file(id: u32, parent: Option<u32>, name: &'static str, icon: &'static str) -> FileEntry {
    FileEntry {
        id,
        parent,
        name,
        icon,
        opens: None,
    }
}

const fn dir(id: u32, parent: Option<u32>, name: &'static str) -> FileEntry {
    file(id, parent, name, lucide::FOLDER)
}

impl FileEntry {
    const fn opens(self, panel: PanelId) -> Self {
        Self {
            opens: Some(panel),
            ..self
        }
    }
}

pub const FILES: &[FileEntry] = &[
    dir(1, None, "assets"),
    dir(2, Some(1), "sprites"),
    file(3, Some(2), "lighthouse.png", lucide::FILE_IMAGE),
    file(4, Some(2), "gull.png", lucide::FILE_IMAGE),
    file(5, Some(2), "sun.png", lucide::FILE_IMAGE),
    dir(6, Some(1), "fonts"),
    file(7, Some(6), "Pixellari.ttf", lucide::FILE_TYPE),
    dir(8, Some(1), "audio"),
    file(9, Some(8), "waves.ogg", lucide::AUDIO_LINES),
    file(10, Some(8), "menu_click.wav", lucide::AUDIO_LINES),
    dir(11, None, "scenes"),
    file(12, Some(11), "title_screen.scene", lucide::CLAPPERBOARD).opens(PanelId::Scene),
    file(13, Some(11), "harbor.scene", lucide::CLAPPERBOARD),
    file(14, Some(11), "pause_menu.scene", lucide::CLAPPERBOARD),
    dir(15, None, "scripts"),
    file(16, Some(15), "menu.rs", lucide::FILE_CODE).opens(PanelId::Script),
    file(17, Some(15), "gulls.rs", lucide::FILE_CODE),
    file(18, Some(15), "player.rs", lucide::FILE_CODE),
    file(19, Some(15), "lib.rs", lucide::FILE_CODE),
    file(20, None, "lumen.toml", lucide::FILE_COG),
    file(21, None, "README.md", lucide::FILE_TEXT),
];

/// The folders that start open.
pub const FILES_OPEN: &[u32] = &[1, 2, 11, 15];

/// What a node of the scene is.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Scene,
    Camera,
    Gradient,
    Sprite,
    Waves,
    Label,
    Container,
    Button,
    Particles,
}

impl NodeKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Scene => "Scene",
            Self::Camera => "Camera2D",
            Self::Gradient => "Gradient",
            Self::Sprite => "Sprite",
            Self::Waves => "Waves",
            Self::Label => "Label",
            Self::Container => "VBox",
            Self::Button => "Button",
            Self::Particles => "Particles",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Scene => lucide::CLAPPERBOARD,
            Self::Camera => lucide::CAMERA,
            Self::Gradient => lucide::SUN,
            Self::Sprite => lucide::IMAGE,
            Self::Waves => lucide::WAVES,
            Self::Label => lucide::TYPE,
            Self::Container => lucide::ROWS_3,
            Self::Button => lucide::RECTANGLE_HORIZONTAL,
            Self::Particles => lucide::SPARKLES,
        }
    }
}

/// One node of `title_screen.scene`, in the scene's own 1280 × 720 units.
#[derive(Clone, PartialEq, Debug)]
pub struct SceneNode {
    pub id: u32,
    pub parent: Option<u32>,
    pub name: &'static str,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub rotation: f64,
    pub opacity: f64,
    pub visible: bool,
    pub script: Option<&'static str>,
}

pub const SCENE_W: f64 = 1280.0;
pub const SCENE_H: f64 = 720.0;

#[allow(clippy::too_many_arguments)]
const fn node(
    id: u32,
    parent: Option<u32>,
    name: &'static str,
    kind: NodeKind,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> SceneNode {
    SceneNode {
        id,
        parent,
        name,
        kind,
        x,
        y,
        w,
        h,
        rotation: 0.0,
        opacity: 1.0,
        visible: true,
        script: None,
    }
}

#[rustfmt::skip]
pub fn scene() -> Vec<SceneNode> {
    use NodeKind::*;
    let script = |path, node| SceneNode { script: Some(path), ..node };
    vec![
        node(1, None, "TitleScreen", Scene, 0.0, 0.0, SCENE_W, SCENE_H),
        node(2, Some(1), "Camera2D", Camera, 0.0, 0.0, SCENE_W, SCENE_H),
        node(3, Some(1), "Sky", Gradient, 0.0, 0.0, SCENE_W, 470.0),
        node(4, Some(1), "Sun", Sprite, 930.0, 96.0, 150.0, 150.0),
        node(5, Some(1), "Sea", Waves, 0.0, 440.0, SCENE_W, 280.0),
        node(6, Some(1), "Lighthouse", Sprite, 150.0, 176.0, 104.0, 300.0),
        script("scripts/gulls.rs", node(7, Some(1), "Gulls", Particles, 700.0, 70.0, 380.0, 170.0)),
        node(8, Some(1), "Logo", Label, 380.0, 132.0, 520.0, 104.0),
        script("scripts/menu.rs", node(9, Some(1), "Menu", Container, 520.0, 300.0, 240.0, 212.0)),
        node(10, Some(9), "PlayButton", Button, 520.0, 300.0, 240.0, 60.0),
        node(11, Some(9), "OptionsButton", Button, 520.0, 376.0, 240.0, 60.0),
        node(12, Some(9), "QuitButton", Button, 520.0, 452.0, 240.0, 60.0),
    ]
}

/// What the three buttons and the logo say.
pub fn caption(id: u32) -> Option<&'static str> {
    match id {
        8 => Some("HARBOR RUN"),
        10 => Some("Play"),
        11 => Some("Options"),
        12 => Some("Quit"),
        _ => None,
    }
}

/// How bad a problem is, and how a log line is marked.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
}

impl Level {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }
}

pub struct Problem {
    pub level: Level,
    pub message: &'static str,
    pub file: &'static str,
    /// The line in `menu.rs`, for the problems that point into it.
    pub line: usize,
    pub col: usize,
}

const fn problem(
    level: Level,
    message: &'static str,
    file: &'static str,
    line: usize,
    col: usize,
) -> Problem {
    Problem {
        level,
        message,
        file,
        line,
        col,
    }
}

#[rustfmt::skip]
pub const PROBLEMS: &[Problem] = &[
    problem(Level::Error, "mismatched types: expected `f32`, found `f64`", "scripts/gulls.rs", 31, 18),
    problem(Level::Warn, "`fade` restarts every time `ready` runs; use `Tween::once`", "scripts/menu.rs", 18, 9),
    problem(Level::Warn, "`Action::Up` and `Action::Down` wrap; the pause menu clamps", "scripts/menu.rs", 29, 12),
    problem(Level::Warn, "waves.ogg is 22 050 Hz and will be resampled to 48 000 Hz", "assets/audio/waves.ogg", 0, 0),
    problem(Level::Info, "Gulls emits 240 particles; the mobile budget is 160", "scenes/title_screen.scene", 0, 0),
];

/// How many problems of `level` the build has.
pub fn problems(level: Level) -> usize {
    PROBLEMS.iter().filter(|p| p.level == level).count()
}

/// The console's lines as the session starts, and the ones it keeps printing.
#[rustfmt::skip]
pub const LOG_SEED: &[(&str, Level, &str, &str)] = &[
    ("14:02:07.118", Level::Info, "lumen", "Lumen 0.14.2 (vulkan, 2560×1440 @ 1.5x)"),
    ("14:02:07.204", Level::Info, "assets", "Indexed 19 files in assets/ in 31 ms"),
    ("14:02:07.311", Level::Debug, "render", "Created swapchain: 3 images, mailbox, Bgra8UnormSrgb"),
    ("14:02:07.402", Level::Info, "scene", "Opened scenes/title_screen.scene: 12 nodes, 2 scripts"),
    ("14:02:07.433", Level::Warn, "assets", "sprites/gull.png is 2048×2048; 512×512 would do"),
    ("14:02:07.590", Level::Info, "scripts", "Compiled harbor_run (debug) in 2.41 s"),
    ("14:02:07.612", Level::Error, "scripts", "gulls.rs:31:18 mismatched types: expected `f32`, found `f64`"),
    ("14:02:07.613", Level::Info, "scripts", "Kept the last good build of gulls.rs"),
    ("14:02:08.020", Level::Debug, "input", "Gamepad 0 connected: Xbox Wireless Controller"),
    ("14:02:08.151", Level::Info, "audio", "waves.ogg looping on bus Ambience at −12 dB"),
    ("14:02:08.400", Level::Info, "lumen", "Play mode: title_screen.scene"),
];

#[rustfmt::skip]
pub const LOG_STREAM: &[(Level, &str, &str)] = &[
    (Level::Debug, "render", "42 draw calls · 3 passes · 1.9 ms GPU"),
    (Level::Info, "lumen", "Autosaved title_screen.scene"),
    (Level::Debug, "physics", "4 sleeping islands, 0 bodies awake"),
    (Level::Info, "scripts", "Hot-reloaded menu.rs in 84 ms"),
    (Level::Debug, "audio", "Ambience bus: 3 voices, peak −14.2 dB"),
    (Level::Warn, "render", "Gulls overdraw 3.1× in tile 12, 4"),
    (Level::Debug, "input", "Focus moved to PlayButton"),
];

/// A track of the timeline: whose property it animates and where its keyframes are, in seconds.
pub struct Track {
    pub node: u32,
    pub label: &'static str,
    pub keys: &'static [f64],
    pub hue: u8,
}

pub const DURATION: f64 = 4.0;

#[rustfmt::skip]
pub const TRACKS: &[Track] = &[
    Track { node: 8, label: "Logo · opacity", keys: &[0.0, 0.6], hue: 1 },
    Track { node: 9, label: "Menu · offset", keys: &[0.4, 1.0, 1.2], hue: 2 },
    Track { node: 7, label: "Gulls · rate", keys: &[0.0, 2.5], hue: 3 },
    Track { node: 2, label: "Camera · zoom", keys: &[0.0, 1.6, 4.0], hue: 4 },
    Track { node: 5, label: "Sea · phase", keys: &[0.0, 2.0, 4.0], hue: 5 },
];

pub const SCRIPT: &str = r#"//! The title screen's menu: the logo fades in, the arrow keys move between
//! the buttons, and Enter starts the harbour.

use lumen::prelude::*;

use crate::scenes::{Harbor, Options};

const BUTTONS: [&str; 3] = ["PlayButton", "OptionsButton", "QuitButton"];

#[derive(Component, Default)]
pub struct Menu {
    focused: usize,
    fade: Tween<f32>,
}

impl Script for Menu {
    fn ready(&mut self, cx: &mut ScriptCx) {
        self.fade = Tween::new(0.0, 1.0, Duration::from_millis(600))
            .ease(Ease::OutCubic);
        cx.node::<Label>("../Logo").set_opacity(0.0);
        cx.focus(BUTTONS[self.focused]);
    }

    fn update(&mut self, cx: &mut ScriptCx, dt: f32) {
        let opacity = self.fade.step(dt);
        cx.node::<Label>("../Logo").set_opacity(opacity);

        let input = cx.input();
        if input.just_pressed(Action::Down) {
            self.focused = (self.focused + 1) % BUTTONS.len();
            cx.focus(BUTTONS[self.focused]);
        }
        if input.just_pressed(Action::Up) {
            self.focused = (self.focused + BUTTONS.len() - 1) % BUTTONS.len();
            cx.focus(BUTTONS[self.focused]);
        }
        if input.just_pressed(Action::Accept) {
            cx.play_sound("audio/menu_click.wav");
            match self.focused {
                0 => cx.change_scene::<Harbor>(Transition::fade(0.4)),
                1 => cx.push_overlay::<Options>(),
                _ => cx.quit(),
            }
        }
    }
}
"#;
