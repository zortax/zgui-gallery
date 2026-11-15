//! The document: pages laid out in advance, each a set of regions of blocks, the way a PDF
//! arrives. Nothing flows from one page to the next when the reader zooms or rotates; every page
//! is a fixed sheet of paper.

/// An A4 sheet, in points. One point is one CSS pixel at 100%.
pub const PAGE_W: f32 = 595.0;
pub const PAGE_H: f32 = 842.0;

/// Names one run of text in the document: a paragraph, a heading, a caption, a list item, a
/// footnote or a reference. Ids follow reading order.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct TextId(pub u32);

/// A run of text and the id search and annotations know it by.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Txt {
    pub id: TextId,
    pub text: &'static str,
}

/// What sort of run a text is, which decides its line height.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Title,
    Abstract,
    Heading,
    Body,
    Caption,
    Note,
    Reference,
}

impl Kind {
    /// The height of one line of this kind of text, in points. A highlight is drawn a line at a
    /// time from this.
    pub fn line(self) -> f32 {
        match self {
            Kind::Title => 24.0,
            Kind::Abstract | Kind::Heading | Kind::Body => 14.0,
            Kind::Caption | Kind::Reference => 12.0,
            Kind::Note => 10.0,
        }
    }
}

/// The figures, each drawn by a component of its own.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Figure {
    Overview,
    Pressure,
    Writes,
    Latency,
    Sensitivity,
    Lead,
}

/// A typeset table: its column heads, its rows and how each column is aligned (`l` or `r`).
#[derive(Debug)]
pub struct Table {
    pub head: &'static [&'static str],
    pub rows: &'static [&'static [&'static str]],
    pub align: &'static str,
}

#[derive(Clone, Debug)]
pub enum Block {
    Title {
        title: Txt,
        authors: &'static str,
        affiliations: &'static [&'static str],
        note: &'static str,
    },
    Abstract(Txt),
    Keywords(&'static str),
    Heading {
        level: u8,
        number: &'static str,
        text: Txt,
    },
    /// A paragraph; `indent` is false for the first after a heading and for one carried over
    /// from the column before.
    Para {
        text: Txt,
        indent: bool,
    },
    Items(Vec<Txt>),
    Equation {
        body: &'static str,
        number: &'static str,
    },
    Figure {
        figure: Figure,
        label: &'static str,
        caption: Txt,
    },
    Table {
        label: &'static str,
        caption: Txt,
        table: &'static Table,
    },
    References(Vec<(u16, Txt)>),
}

/// A band of a page: across its full width, or in two columns.
#[derive(Clone, Debug)]
pub enum Region {
    Full(Vec<Block>),
    Columns(Vec<Block>, Vec<Block>),
}

#[derive(Clone, Debug)]
pub struct Page {
    pub regions: Vec<Region>,
    /// Notes at the foot of a column: the column (0 or 1), the mark and the text.
    pub footnotes: Vec<(usize, &'static str, Txt)>,
}

/// A run of text as search and the annotations see it: where it is and what it says.
#[derive(Copy, Clone, Debug)]
pub struct TextRef {
    pub id: TextId,
    pub page: usize,
    pub kind: Kind,
    pub text: &'static str,
}

/// An entry of the outline.
#[derive(Copy, Clone, Debug)]
pub struct Heading {
    pub id: TextId,
    pub page: usize,
    pub level: u8,
    pub number: &'static str,
    pub text: &'static str,
}

#[derive(Debug, Default)]
pub struct Doc {
    pub pages: Vec<Page>,
    /// Every run of text, indexed by its id.
    pub texts: Vec<TextRef>,
    pub headings: Vec<Heading>,
}

impl Doc {
    pub fn text(&self, id: TextId) -> TextRef {
        self.texts[id.0 as usize]
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

/// Writes a document a block at a time, giving every run of text the next id. `data.rs` reads
/// like the paper because of it.
#[derive(Default)]
pub struct Builder {
    doc: Doc,
    /// Where the next block goes: the full-width region, or column 0 or 1.
    column: Option<usize>,
}

impl Builder {
    fn txt(&mut self, kind: Kind, text: &'static str) -> Txt {
        let id = TextId(self.doc.texts.len() as u32);
        let page = self.doc.pages.len() - 1;
        self.doc.texts.push(TextRef {
            id,
            page,
            kind,
            text,
        });
        Txt { id, text }
    }

    fn push(&mut self, block: Block) {
        let page = self.doc.pages.last_mut().expect("a page to write on");
        match (self.column, page.regions.last_mut()) {
            (None, Some(Region::Full(blocks))) => blocks.push(block),
            (Some(0), Some(Region::Columns(left, _))) => left.push(block),
            (Some(_), Some(Region::Columns(_, right))) => right.push(block),
            _ => panic!("a block outside a region"),
        }
    }

    pub fn page(&mut self) {
        self.doc.pages.push(Page {
            regions: Vec::new(),
            footnotes: Vec::new(),
        });
    }

    /// Starts a band across the page.
    pub fn full(&mut self) {
        self.column = None;
        self.doc
            .pages
            .last_mut()
            .expect("a page")
            .regions
            .push(Region::Full(Vec::new()));
    }

    /// Starts a band of two columns; blocks go into the left one.
    pub fn columns(&mut self) {
        self.column = Some(0);
        self.doc
            .pages
            .last_mut()
            .expect("a page")
            .regions
            .push(Region::Columns(Vec::new(), Vec::new()));
    }

    /// Moves on to the right column.
    pub fn next_column(&mut self) {
        self.column = Some(1);
    }

    pub fn title(
        &mut self,
        title: &'static str,
        authors: &'static str,
        affiliations: &'static [&'static str],
        note: &'static str,
    ) {
        let title = self.txt(Kind::Title, title);
        self.push(Block::Title {
            title,
            authors,
            affiliations,
            note,
        });
    }

    pub fn abstract_(&mut self, text: &'static str) {
        let txt = self.txt(Kind::Abstract, text);
        self.outline(1, "", "Abstract", txt.id);
        self.push(Block::Abstract(txt));
    }

    pub fn keywords(&mut self, text: &'static str) {
        self.push(Block::Keywords(text));
    }

    fn outline(&mut self, level: u8, number: &'static str, text: &'static str, id: TextId) {
        let page = self.doc.pages.len() - 1;
        self.doc.headings.push(Heading {
            id,
            page,
            level,
            number,
            text,
        });
    }

    fn heading(&mut self, level: u8, number: &'static str, text: &'static str) {
        let txt = self.txt(Kind::Heading, text);
        self.outline(level, number, text, txt.id);
        self.push(Block::Heading {
            level,
            number,
            text: txt,
        });
    }

    /// A section.
    pub fn h1(&mut self, number: &'static str, text: &'static str) {
        self.heading(1, number, text);
    }

    /// A subsection.
    pub fn h2(&mut self, number: &'static str, text: &'static str) {
        self.heading(2, number, text);
    }

    /// A paragraph after a heading or a figure, set flush.
    pub fn first(&mut self, text: &'static str) {
        let text = self.txt(Kind::Body, text);
        self.push(Block::Para {
            text,
            indent: false,
        });
    }

    /// A paragraph, indented.
    pub fn p(&mut self, text: &'static str) {
        let text = self.txt(Kind::Body, text);
        self.push(Block::Para { text, indent: true });
    }

    pub fn items(&mut self, items: &[&'static str]) {
        let items = items.iter().map(|t| self.txt(Kind::Body, t)).collect();
        self.push(Block::Items(items));
    }

    pub fn equation(&mut self, body: &'static str, number: &'static str) {
        self.push(Block::Equation { body, number });
    }

    pub fn figure(&mut self, figure: Figure, label: &'static str, caption: &'static str) {
        let caption = self.txt(Kind::Caption, caption);
        self.push(Block::Figure {
            figure,
            label,
            caption,
        });
    }

    pub fn table(&mut self, label: &'static str, caption: &'static str, table: &'static Table) {
        let caption = self.txt(Kind::Caption, caption);
        self.push(Block::Table {
            label,
            caption,
            table,
        });
    }

    pub fn references(&mut self, heading: bool, first: u16, entries: &[&'static str]) {
        if heading {
            let txt = self.txt(Kind::Heading, "References");
            self.outline(1, "", "References", txt.id);
            self.push(Block::Heading {
                level: 1,
                number: "",
                text: txt,
            });
        }
        let entries = entries
            .iter()
            .enumerate()
            .map(|(i, t)| (first + i as u16, self.txt(Kind::Reference, t)))
            .collect();
        self.push(Block::References(entries));
    }

    /// A note at the foot of the current column.
    pub fn footnote(&mut self, mark: &'static str, text: &'static str) {
        let txt = self.txt(Kind::Note, text);
        let column = self.column.unwrap_or(0);
        self.doc
            .pages
            .last_mut()
            .expect("a page")
            .footnotes
            .push((column, mark, txt));
    }

    pub fn finish(self) -> Doc {
        self.doc
    }
}
