use zgui::prelude::*;
use zgui::view::time::IntervalHandle;

use super::data::{CURRENT_PAGE, PAGE_COUNT, PRINTERS};

/// The print dialog's settings, the preview's sheet, and the job once it is sent. The values
/// the `Select`s and radios bind are their item names; `print_settings.rs` reads them back.
#[derive(Copy, Clone)]
pub struct PrintJob {
    pub printer: RwSignal<String, LocalStorage>,
    pub copies: RwSignal<u32, LocalStorage>,
    pub collate: RwSignal<bool, LocalStorage>,
    /// `all`, `current` or `range`.
    pub pages: RwSignal<String, LocalStorage>,
    pub range: RwSignal<String, LocalStorage>,
    pub paper: RwSignal<String, LocalStorage>,
    pub landscape: RwSignal<bool, LocalStorage>,
    /// `off`, `long` or `short`.
    pub sides: RwSignal<String, LocalStorage>,
    pub grayscale: RwSignal<bool, LocalStorage>,
    pub per_sheet: RwSignal<String, LocalStorage>,
    pub margins: RwSignal<String, LocalStorage>,
    /// In percent.
    pub scale: RwSignal<f64, LocalStorage>,
    /// The sheet the preview shows, from 0.
    pub sheet: RwSignal<u32, LocalStorage>,
    /// Pages sent so far, while the job prints.
    pub sent: RwSignal<Option<u32>, LocalStorage>,
    pub(super) job: StoredValue<Option<IntervalHandle>, LocalStorage>,
}

impl PrintJob {
    pub fn new() -> Self {
        Self {
            printer: RwSignal::new_local("0".to_owned()),
            copies: RwSignal::new_local(1),
            collate: RwSignal::new_local(true),
            pages: RwSignal::new_local("all".to_owned()),
            range: RwSignal::new_local("1-3, 5".to_owned()),
            paper: RwSignal::new_local("0".to_owned()),
            landscape: RwSignal::new_local(false),
            sides: RwSignal::new_local("long".to_owned()),
            grayscale: RwSignal::new_local(true),
            per_sheet: RwSignal::new_local("1".to_owned()),
            margins: RwSignal::new_local("0".to_owned()),
            scale: RwSignal::new_local(100.0),
            sheet: RwSignal::new_local(0),
            sent: RwSignal::new_local(None),
            job: StoredValue::new_local(None),
        }
    }

    /// The dialog opens on the first sheet, with nothing printing. The settings stay as they
    /// were left, as a print dialog remembers them.
    pub fn reset(self) {
        self.stop();
        self.sheet.set(0);
    }

    /// Stops a job that is printing.
    pub fn stop(self) {
        self.job.set_value(None);
        self.sent.set(None);
    }

    pub fn printer_index(self) -> usize {
        self.printer
            .with(|p| p.parse().unwrap_or(0))
            .min(PRINTERS.len() - 1)
    }

    /// Whether the printer can print in colour. A black-and-white one prints in grayscale
    /// whatever the setting says.
    pub fn colour_possible(self) -> bool {
        PRINTERS[self.printer_index()].colour
    }

    pub fn in_grayscale(self) -> bool {
        self.grayscale.get() || !self.colour_possible()
    }

    pub fn set_copies(self, copies: u32) {
        self.copies.set(copies.clamp(1, 99));
    }

    pub fn set_pages(self, pages: String) {
        self.pages.set(pages);
        self.sheet.set(0);
    }

    pub fn set_range(self, range: String) {
        self.range.set(range);
        self.sheet.set(0);
    }

    pub fn set_per_sheet(self, per_sheet: String) {
        self.per_sheet.set(per_sheet);
        self.sheet.set(0);
    }

    pub fn per_sheet_count(self) -> u32 {
        self.per_sheet.with(|n| n.parse().unwrap_or(1))
    }

    /// The pages to print, or what is wrong with the range.
    pub fn chosen(self) -> Result<Vec<u32>, String> {
        match self.pages.get().as_str() {
            "current" => Ok(vec![CURRENT_PAGE]),
            "range" => parse_range(&self.range.get(), PAGE_COUNT),
            _ => Ok((1..=PAGE_COUNT).collect()),
        }
    }

    /// The pages to print, the whole document while the range is not valid.
    pub fn pages_or_all(self) -> Vec<u32> {
        self.chosen().unwrap_or_else(|_| (1..=PAGE_COUNT).collect())
    }

    /// How many sheet sides the job prints on.
    pub fn sides_count(self) -> u32 {
        (self.pages_or_all().len() as u32).div_ceil(self.per_sheet_count())
    }

    /// How many sheets of paper one copy takes.
    pub fn paper_count(self) -> u32 {
        let sides = self.sides_count();
        if self.sides.with(|s| s == "off") {
            sides
        } else {
            sides.div_ceil(2)
        }
    }

    pub fn step_sheet(self, by: i32) {
        let last = self.sides_count().saturating_sub(1);
        self.sheet
            .update(|sheet| *sheet = sheet.saturating_add_signed(by).min(last));
    }
}

/// Reads a page range such as `1-3, 5`: pages and spans, separated by commas, each within
/// the document. Pages come back in order, each once.
pub fn parse_range(text: &str, count: u32) -> Result<Vec<u32>, String> {
    let mut pages = Vec::new();
    for part in text.split(',').map(str::trim) {
        if part.is_empty() {
            continue;
        }
        let (from, to) = match part.split_once('-') {
            Some((from, to)) => (from.trim(), to.trim()),
            None => (part, part),
        };
        let (Ok(from), Ok(to)) = (from.parse::<u32>(), to.parse::<u32>()) else {
            return Err("Use page numbers and ranges, such as 1-3, 5".to_owned());
        };
        if from == 0 || to > count || from > to {
            return Err(format!(
                "Pages must be between 1 and {count}, and ranges run upwards"
            ));
        }
        pages.extend(from..=to);
    }
    if pages.is_empty() {
        return Err("Enter the pages to print, such as 1-3, 5".to_owned());
    }
    pages.sort_unstable();
    pages.dedup();
    Ok(pages)
}
