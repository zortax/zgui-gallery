//! Pages and the history of moving between them.
//!
//! The gallery has no URLs. A page is a [`PageEntry`] with a slug, and [`Nav`] holds which slug
//! is on screen and the back and forward stacks.

use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::LocalStorage;

/// The part of the sidebar a page is listed in.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Section {
    /// Introduction, installation and the framework concepts.
    GettingStarted,
    /// Tokens, theming, icons, typography and motion.
    Foundations,
    /// One page per zgui-ui component.
    Components,
    /// Complete screens composed from components.
    Blocks,
    /// zgui-editor, zgui-terminal and zgui-flow.
    Ecosystem,
    /// The theme builder, the theme gallery and the icon browser.
    Tools,
}

impl Section {
    /// Every section, in sidebar order.
    pub const ALL: &'static [Self] = &[
        Self::GettingStarted,
        Self::Foundations,
        Self::Components,
        Self::Blocks,
        Self::Ecosystem,
        Self::Tools,
    ];

    /// The sidebar heading.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::GettingStarted => "Getting started",
            Self::Foundations => "Foundations",
            Self::Components => "Components",
            Self::Blocks => "Blocks",
            Self::Ecosystem => "Ecosystem",
            Self::Tools => "Tools",
        }
    }
}

/// One page of the gallery.
#[derive(Clone, Copy)]
pub struct PageEntry {
    /// The identity of the page, for example `button` or `blocks/shopping-cart`.
    pub slug: &'static str,
    /// The sidebar and heading text.
    pub title: &'static str,
    /// Where the sidebar lists it.
    pub section: Section,
    /// A sub-heading inside the section, for example `Forms`. Empty for none.
    pub group: &'static str,
    /// One sentence for the command palette and the page lead.
    pub summary: &'static str,
    /// Extra words the command palette matches.
    pub keywords: &'static [&'static str],
    /// A marker such as `New`, shown beside the sidebar entry.
    pub badge: Option<&'static str>,
    /// Builds the page.
    pub render: fn() -> AnyView,
}

impl PageEntry {
    /// Whether every word of `query` occurs in the title, the summary or a keyword.
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        query.split_whitespace().all(|word| {
            let word = word.to_lowercase();
            self.title.to_lowercase().contains(&word)
                || self.summary.to_lowercase().contains(&word)
                || self.keywords.iter().any(|keyword| keyword.contains(&word))
        })
    }
}

/// Every page, shared through context.
#[derive(Clone)]
pub struct Pages(pub Rc<[PageEntry]>);

impl Pages {
    /// The page with `slug`.
    #[must_use]
    pub fn find(&self, slug: &str) -> Option<PageEntry> {
        self.0.iter().find(|page| page.slug == slug).copied()
    }

    /// The pages of `section`, in registry order.
    pub fn in_section(&self, section: Section) -> impl Iterator<Item = PageEntry> + '_ {
        self.0
            .iter()
            .filter(move |page| page.section == section)
            .copied()
    }
}

/// Which page is on screen, and where back and forward lead.
#[derive(Copy, Clone)]
pub struct Nav {
    current: RwSignal<&'static str, LocalStorage>,
    back: RwSignal<Vec<&'static str>, LocalStorage>,
    forward: RwSignal<Vec<&'static str>, LocalStorage>,
}

impl Nav {
    /// A history that starts at `slug`.
    #[must_use]
    pub fn new(slug: &'static str) -> Self {
        Self {
            current: RwSignal::new_local(slug),
            back: RwSignal::new_local(Vec::new()),
            forward: RwSignal::new_local(Vec::new()),
        }
    }

    /// The slug on screen. Tracks.
    #[must_use]
    pub fn current(&self) -> &'static str {
        self.current.get()
    }

    /// The slug on screen, as a signal.
    #[must_use]
    pub fn current_signal(&self) -> Signal<&'static str, LocalStorage> {
        self.current.into()
    }

    /// Opens `slug`, pushing the page on screen onto the back stack.
    pub fn navigate(&self, slug: &'static str) {
        let from = self.current.get_untracked();
        if from == slug {
            return;
        }
        self.back.update(|stack| stack.push(from));
        self.forward.update(Vec::clear);
        self.current.set(slug);
    }

    /// Goes back one page, when there is one.
    pub fn go_back(&self) {
        let Some(to) = self.back.try_update(Vec::pop).flatten() else {
            return;
        };
        let from = self.current.get_untracked();
        self.forward.update(|stack| stack.push(from));
        self.current.set(to);
    }

    /// Goes forward one page, when there is one.
    pub fn go_forward(&self) {
        let Some(to) = self.forward.try_update(Vec::pop).flatten() else {
            return;
        };
        let from = self.current.get_untracked();
        self.back.update(|stack| stack.push(from));
        self.current.set(to);
    }

    /// Whether there is a page to go back to. Tracks.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.back.with(|stack| !stack.is_empty())
    }

    /// Whether there is a page to go forward to. Tracks.
    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        self.forward.with(|stack| !stack.is_empty())
    }
}

/// The history from the gallery shell.
///
/// # Panics
///
/// Panics outside the shell.
#[must_use]
pub fn use_nav() -> Nav {
    use_local_context::<Nav>().expect("the gallery shell provides navigation")
}

/// The page registry from the gallery shell.
///
/// # Panics
///
/// Panics outside the shell.
#[must_use]
pub fn use_pages() -> Pages {
    use_local_context::<Pages>().expect("the gallery shell provides the page registry")
}
