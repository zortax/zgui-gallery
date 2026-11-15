use core::time::Duration;

use zgui::prelude::*;

use super::data::{CURRENT, DOCUMENTS, PRINTERS, PrinterStatus};
use super::dialogs::Dialogs;

/// How long the printer takes over one page, as the dialog shows it.
const PER_PAGE: Duration = Duration::from_millis(450);

/// Sending a job: the dialog stays, at the same size, and shows the pages going out.
impl Dialogs {
    /// Whether Print can be pressed: the printer is there and the pages make sense.
    pub fn can_print(self) -> bool {
        let print = self.print;
        PRINTERS[print.printer_index()].status != PrinterStatus::Offline
            && print.chosen().is_ok()
            && print.sent.get().is_none()
    }

    /// How many pages the job sends, every copy counted.
    pub fn job_pages(self) -> u32 {
        let print = self.print;
        print.pages_or_all().len() as u32 * print.copies.get()
    }

    pub fn start_print(self) {
        let print = self.print;
        if !self.can_print() {
            return;
        }
        print.sent.set(Some(0));
        let total = self.job_pages();
        let printer = PRINTERS[print.printer_index()].name;
        let handle = self.timers.with_value(|timers| {
            timers.as_ref().map(|timers| {
                timers.set_interval(PER_PAGE, move || {
                    let sent = print.sent.get_untracked().unwrap_or(0) + 1;
                    if sent < total {
                        print.sent.set(Some(sent));
                    } else {
                        let pages = if total == 1 {
                            "1 page".to_owned()
                        } else {
                            format!("{total} pages")
                        };
                        let name = DOCUMENTS[CURRENT].name;
                        self.finish(format!("Printed {name}: {pages} sent to {printer}"));
                    }
                })
            })
        });
        print.job.set_value(handle);
    }

    /// The line under the progress bar while the job prints.
    pub fn print_progress(self) -> (String, f64) {
        let total = self.job_pages().max(1);
        let sent = self.print.sent.get().unwrap_or(0);
        let printer = PRINTERS[self.print.printer_index()].name;
        let line = format!(
            "Sending page {} of {total} to {printer}",
            (sent + 1).min(total)
        );
        (line, f64::from(sent) / f64::from(total) * 100.0)
    }
}
