//! The annotations the document arrives with, from the paper's co-authors.

use zgui::prelude::*;

use super::annotation::{Annotation, Ink, Mark, Spot};
use super::reader::Reader;

/// A highlight in the run that holds `phrase`, from one place on its lines to another (a line,
/// and a position across the page in points). It becomes a highlight once the run has been
/// measured.
pub struct Seed {
    pub id: u32,
    pub phrase: &'static str,
    pub from: (u16, f32),
    pub to: (u16, f32),
    pub ink: Ink,
    pub author: &'static str,
    pub when: &'static str,
}

pub fn annotations() -> (Vec<Annotation>, Vec<Seed>) {
    let notes = vec![
        Annotation {
            id: 4,
            page: 3,
            mark: Mark::Note {
                at: (548.0, 352.0),
                body: "Is P* the same for every trace? Say so here as well, not only in §5.5."
                    .to_owned(),
            },
            author: "Mikkel Lind",
            when: "4 Mar".to_owned(),
        },
        Annotation {
            id: 5,
            page: 8,
            mark: Mark::Note {
                at: (30.0, 352.0),
                body: "Add the size-aware admission paper from last year's FAST here.".to_owned(),
            },
            author: "Chidi Achebe",
            when: "6 Mar".to_owned(),
        },
    ];
    let seeds = vec![
        Seed {
            id: 1,
            phrase: "forecasts eviction pressure 30 to 120 seconds ahead",
            from: (4, 238.0),
            to: (4, 459.0),
            ink: Ink::Yellow,
            author: "Yuki Tanabe",
            when: "2 Mar",
        },
        Seed {
            id: 2,
            phrase: "bursts account for 9% of the time but 41% of flash writes",
            from: (1, 207.0),
            to: (2, 224.0),
            ink: Ink::Yellow,
            author: "Yuki Tanabe",
            when: "2 Mar",
        },
        Seed {
            id: 3,
            phrase: "Tidewater loses 0.2 to 0.3 points",
            from: (4, 93.0),
            to: (4, 245.0),
            ink: Ink::Green,
            author: "Mikkel Lind",
            when: "4 Mar",
        },
    ];
    (notes, seeds)
}

impl Reader {
    /// Turns the seeds into highlights, now that their runs have been measured.
    pub(super) fn plant_seeds(self) {
        let seeds = std::mem::take(&mut *self.seeds.write_value());
        let doc = self.doc();
        let planted = seeds.into_iter().filter_map(|seed| {
            let text = doc.texts.iter().find(|t| t.text.contains(seed.phrase))?;
            self.rect(text.id)?;
            let spot = |(line, x): (u16, f32)| Spot {
                text: text.id,
                line,
                x,
            };
            Some(Annotation {
                id: seed.id,
                page: text.page,
                mark: Mark::Highlight {
                    from: spot(seed.from),
                    to: spot(seed.to),
                    ink: seed.ink,
                    quote: Some(seed.phrase),
                },
                author: seed.author,
                when: seed.when.to_owned(),
            })
        });
        let planted: Vec<_> = planted.collect();
        self.annotations.update(|all| all.extend(planted));
    }
}
