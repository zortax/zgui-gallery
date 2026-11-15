//! The applications: what each is called, its icon, where its window opens and how small the
//! window may get.

use gallery_kit::icons::lucide;

use super::geometry::Rect;

/// One application. Each has at most one window, as on a phone or in a kiosk session.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum App {
    Files,
    Terminal,
    Notes,
    Calculator,
    Settings,
    About,
}

/// Every application, in dock order.
pub const APPS: [App; 6] = [
    App::Files,
    App::Terminal,
    App::Notes,
    App::Calculator,
    App::Settings,
    App::About,
];

impl App {
    pub fn index(self) -> usize {
        self as usize
    }

    /// The name in the panel and under the switcher's thumbnails.
    pub fn name(self) -> &'static str {
        match self {
            App::Files => "Files",
            App::Terminal => "Terminal",
            App::Notes => "Notes",
            App::Calculator => "Calculator",
            App::Settings => "Settings",
            App::About => "About",
        }
    }

    /// The window's title until the application sets its own.
    pub fn title(self) -> &'static str {
        match self {
            App::About => "About This Computer",
            other => other.name(),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            App::Files => lucide::FOLDER,
            App::Terminal => lucide::SQUARE_TERMINAL,
            App::Notes => lucide::NOTEBOOK_PEN,
            App::Calculator => lucide::CALCULATOR,
            App::Settings => lucide::SETTINGS,
            App::About => lucide::INFO,
        }
    }

    /// Selector-visible name, for the colours of its icon.
    pub fn id(self) -> &'static str {
        match self {
            App::Files => "files",
            App::Terminal => "terminal",
            App::Notes => "notes",
            App::Calculator => "calculator",
            App::Settings => "settings",
            App::About => "about",
        }
    }

    /// Where the window opens, in the desktop's coordinates.
    pub fn home(self) -> Rect {
        match self {
            App::Files => Rect::new(112.0, 22.0, 480.0, 318.0),
            App::Terminal => Rect::new(232.0, 236.0, 560.0, 340.0),
            App::Notes => Rect::new(572.0, 44.0, 336.0, 290.0),
            App::Calculator => Rect::new(620.0, 110.0, 276.0, 380.0),
            App::Settings => Rect::new(170.0, 36.0, 580.0, 384.0),
            App::About => Rect::new(290.0, 30.0, 360.0, 480.0),
        }
    }

    /// The smallest the window may be resized to.
    pub fn min(self) -> (f32, f32) {
        match self {
            App::Files => (400.0, 240.0),
            App::Terminal => (320.0, 180.0),
            App::Notes => (260.0, 200.0),
            App::Calculator => (260.0, 340.0),
            App::Settings => (480.0, 300.0),
            App::About => (340.0, 470.0),
        }
    }
}
