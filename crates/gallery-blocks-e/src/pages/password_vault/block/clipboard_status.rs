use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::countdown_ring::CountdownRingProps;
use super::data::{CLIPBOARD_CLEAR, ITEMS};
use super::vault::{Copied, Vault};

/// What is on the clipboard and when it will be cleared, with a ring that empties over the
/// 30 seconds.
///
/// The slot is always there at one width and only fades in, so a copy moves nothing in the
/// status bar. Each copy mounts a fresh ring, and a fresh element starts its animation from
/// the beginning.
#[component]
pub fn ClipboardStatus(vault: Vault) -> impl IntoView {
    let what = move || match vault.copied.get() {
        Some(Copied::Field(index, field)) => format!("{} copied", ITEMS[index].fields[field].label),
        Some(Copied::Generated) => "Generated password copied".to_owned(),
        None => String::new(),
    };
    let left = move || format!("{:02}", vault.clip_left.get());
    let active = move || (vault.clip_left.get() > 0).then(|| "true".to_owned());
    let copies = move || vec![vault.clip_count.get()];

    view! {
        row(class = "vault-clip", attr:data-active = active) {
            box(class = "vault-clip__ring") {
                for _copy in move || copies(), key = |n: &u32| *n {
                    CountdownRing(period = f64::from(CLIPBOARD_CLEAR))
                }
            }
            // Only what was copied is announced, not every second of the countdown.
            text(class = "vault-clip__what", a11y:live = zgui::vocab::Live::Polite) {{move || what()}}
            row(class = "vault-clip__left") {
                text {"clears in"}
                text(class = "vault-clip__seconds") {{move || left()}}
                text {"s"}
            }
            control(
                class = "vault-clip__clear",
                a11y:label = "Clear the clipboard now",
                on:click = move |_| vault.clear_clipboard()
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
