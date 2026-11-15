use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::{Memo, RenderEffect};
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::active_item::ActiveItem;
use super::fuzzy;
use super::kb::Kb;
use super::switcher_row::SwitcherRowProps;

/// The height of one result, in CSS pixels. The list is always eight of them tall.
pub const HIT: f32 = 44.0;

/// One note the switcher found, with the letters of its title that matched.
#[derive(Clone, PartialEq, Debug)]
pub struct Hit {
    pub id: u32,
    pub matched: Vec<usize>,
}

impl Kb {
    /// The notes matching a query, best first. `#tag` keeps the notes with a tag that starts so,
    /// and the rest of the query is matched fuzzily against the titles. With no query, the open
    /// tabs come first and the rest follow by name.
    pub fn search(self, query: &str) -> Vec<Hit> {
        let (tag, words) = match query.trim_start().strip_prefix('#') {
            Some(rest) => {
                let (tag, words) = rest.split_once(' ').unwrap_or((rest, ""));
                (Some(tag.to_lowercase()), words)
            }
            None => (None, query),
        };
        let tabs = self.tabs.get();
        let mut hits: Vec<(i32, String, Hit)> = self.notes.with(|notes| {
            notes
                .iter()
                .filter(|note| {
                    tag.as_ref().is_none_or(|tag| {
                        self.index.with(|index| {
                            index.tags.get(&note.id).is_some_and(|tags| {
                                tags.iter().any(|t| t.to_lowercase().starts_with(tag))
                            })
                        })
                    })
                })
                .filter_map(|note| {
                    let (score, matched) = fuzzy::score(words, &note.title)?;
                    let recent = tabs.iter().position(|&t| t == note.id);
                    let bonus = recent.map_or(0, |at| 40 - at as i32);
                    let hit = Hit {
                        id: note.id,
                        matched,
                    };
                    Some((score + bonus, note.title.to_lowercase(), hit))
                })
                .collect()
        });
        hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        hits.into_iter().map(|(_, _, hit)| hit).collect()
    }
}

/// Ctrl+P: find a note by typing a few letters of its title, in order, anywhere in it.
///
/// It is a dialog of fixed size. The list is always eight results tall and keeps its
/// scrollbar's gutter, and "nothing found" takes the same room, so typing never resizes it.
#[component]
pub fn QuickSwitcher(kb: Kb) -> impl IntoView {
    view! {
        Dialog(open = kb.switcher) {
            DialogContent(dismiss_control = false, class = "kb-switcher") {
                DialogTitle(class = "kb-switcher__title") {"Quick switcher"}
                SwitcherBody(kb = kb)
            }
        }
    }
}

#[component]
fn SwitcherBody(kb: Kb) -> impl IntoView {
    let query = RwSignal::new_local(kb.query.get_untracked());
    let pick = RwSignal::new_local(0_usize);
    let hits = Memo::new(move |_| kb.search(&query.get()));
    let item = ActiveItem::new();
    let list = NodeRef::new();
    let field = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if field.get().is_some() {
            field.focus();
            field.select_all();
        }
    });
    on_cleanup_local(move || drop(focus));
    let typed = UnsyncCallback::new(move |_: String| pick.set(0));
    let creates = move || {
        hits.with(Vec::is_empty) && !query.with(|q| q.trim().is_empty() || q.starts_with('#'))
    };

    // Opens what is picked, or makes the note the query names when nothing matches.
    let choose = move |at: usize, new_tab: bool| {
        kb.switcher.set(false);
        match hits.with_untracked(|hits| hits.get(at).map(|h| h.id)) {
            Some(id) if new_tab => kb.open_in_tab(id),
            Some(id) => kb.open(id),
            None if creates() => {
                kb.create_from_link(query.get_untracked().trim());
            }
            None => {}
        }
    };
    let step = move |by: i32| {
        let count = hits.with_untracked(Vec::len) as i32;
        if count > 0 {
            let next = (pick.get_untracked() as i32 + by).rem_euclid(count) as usize;
            pick.set(next);
            keep_in_view(list, next);
        }
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        match &ev.key {
            Key::Named(NamedKey::ArrowDown) => step(1),
            Key::Named(NamedKey::ArrowUp) => step(-1),
            Key::Named(NamedKey::Enter) => choose(pick.get_untracked(), ev.modifiers.primary()),
            _ => return,
        }
        ev.prevent_default();
        ev.stop_propagation();
    };
    let flag = |on: bool| on.then(|| "true".to_owned());

    view! {
        column(class = "kb-switcher__body") {
            row(class = "kb-switcher__field") {
                Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
                Input(
                    node_ref = field,
                    value = query,
                    on_change = typed,
                    placeholder = "Find or create a note…",
                    label = "Note to open",
                    class = "kb-switcher__input",
                    a11y:active_descendant = move || item.id(),
                    on:key_down = on_key
                )
            }
            stack(class = "kb-switcher__results") {
                scroll(node_ref = list, class = "kb-switcher__list", a11y:role = {Role::ListBox}, a11y:label = "Notes") {
                    // Keyed by the letters that matched too, so a row redraws its marks as the
                    // query changes.
                    for hit in move || hits.get(), key = |hit: &Hit| (hit.id, hit.matched.clone()) {
                        SwitcherRow(
                            kb = kb,
                            hit = hit,
                            hits = hits,
                            pick = pick,
                            item = item,
                            on_choose = UnsyncCallback::new(move |(at, new_tab): (usize, bool)| choose(at, new_tab))
                        )
                    }
                }
                column(class = "kb-switcher__none", attr:data-shown = move || flag(hits.with(Vec::is_empty))) {
                    Lucide(icon = lucide::FILE_SEARCH, size = IconSize::Lg)
                    text(class = "kb-switcher__none-title") {{move || {
                        if creates() {
                            format!("No note called “{}”", query.get().trim())
                        } else {
                            "No notes match".to_owned()
                        }
                    }}}
                    text(class = "kb-switcher__none-hint", attr:data-shown = move || flag(creates())) {
                        "Press Enter to create it"
                    }
                }
            }
            row(class = "kb-switcher__foot") {
                Hint(keys = "↑↓", what = "to move")
                Hint(keys = "↵", what = "to open")
                Hint(keys = "Ctrl ↵", what = "in a new tab")
                Hint(keys = "#", what = "for a tag")
                spacer()
                Hint(keys = "Esc", what = "to close")
            }
        }
    }
}

#[component]
fn Hint(keys: &'static str, what: &'static str) -> impl IntoView {
    view! {
        row(class = "kb-switcher__hint") {
            Kbd {{keys}}
            text {{what}}
        }
    }
}

/// Keeps the result at `at` inside the list's scroll region.
fn keep_in_view(list: NodeRef, at: usize) {
    let Some(port) = list.bounds() else { return };
    let scale = list.scale();
    let top = at as f32 * HIT * scale;
    let bottom = top + HIT * scale;
    let y = list.scroll_offset().y.0;
    let height = port.size.height.0;
    let to = if top < y {
        top
    } else if bottom > y + height {
        bottom - height
    } else {
        return;
    };
    list.scroll_to(
        ScrollTarget::Offset(Point::new(DevicePx(0.0), DevicePx(to))),
        ScrollBehavior::Instant,
    );
}
