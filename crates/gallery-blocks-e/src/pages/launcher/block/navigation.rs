use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::clips::ClipFilter;
use super::emoji_layout::{EMOJI_HEAD, PITCH};
use super::results::{HEAD, ROW};
use super::state::{Mode, RootPick, Runner};

/// Moving the selection, by the keyboard and the pointer, and keeping it in view.
impl Runner {
    /// Selects the first thing the current search shows: the calculator's answer when there
    /// is one, and scrolls the list back to the top.
    pub fn select_first(self) {
        match self.mode.get_untracked() {
            Mode::Root => {
                let pick = if self.answer.with_untracked(Option::is_some) {
                    Some(RootPick::Answer)
                } else {
                    self.layout
                        .with_untracked(|l| l.order.first().map(|r| RootPick::Row(*r)))
                };
                self.root_pick.set(pick);
            }
            Mode::Emoji => self.emoji_pick.set(
                self.emoji_layout
                    .with_untracked(|l| l.order.first().copied()),
            ),
            Mode::Clipboard => self.clip_pick.set(
                self.clip_layout
                    .with_untracked(|l| l.order.first().copied()),
            ),
        }
        self.scroller().scroll_to(
            ScrollTarget::Offset(Point::new(DevicePx(0.0), DevicePx(0.0))),
            ScrollBehavior::Instant,
        );
    }

    fn scroller(self) -> NodeRef {
        match self.mode.get_untracked() {
            Mode::Root => self.root_scroll,
            Mode::Emoji => self.emoji_scroll,
            Mode::Clipboard => self.clip_scroll,
        }
    }

    /// The root sequence the arrows walk: the answer, if there is one, then the rows.
    fn root_sequence(self) -> Vec<RootPick> {
        let answer = self
            .answer
            .with_untracked(Option::is_some)
            .then_some(RootPick::Answer);
        answer
            .into_iter()
            .chain(self.layout.with_untracked(|l| {
                l.order
                    .iter()
                    .map(|r| RootPick::Row(*r))
                    .collect::<Vec<_>>()
            }))
            .collect()
    }

    /// Up and Down in a list, Left and Right in the emoji grid: `delta` places along the
    /// sequence, stopping at its ends.
    pub fn step(self, delta: isize) {
        fn moved<T: PartialEq + Copy>(items: &[T], at: Option<T>, delta: isize) -> Option<T> {
            let last = items.len().checked_sub(1)?;
            let from = at.and_then(|a| items.iter().position(|i| *i == a));
            let to = match from {
                Some(from) => (from as isize + delta).clamp(0, last as isize) as usize,
                None => 0,
            };
            Some(items[to])
        }
        match self.mode.get_untracked() {
            Mode::Root => {
                let picked = moved(&self.root_sequence(), self.root_pick.get_untracked(), delta);
                self.root_pick.set(picked);
            }
            Mode::Emoji => {
                let order = self.emoji_layout.with_untracked(|l| l.order.clone());
                self.emoji_pick
                    .set(moved(&order, self.emoji_pick.get_untracked(), delta));
            }
            Mode::Clipboard => {
                let order = self.clip_layout.with_untracked(|l| l.order.clone());
                self.clip_pick
                    .set(moved(&order, self.clip_pick.get_untracked(), delta));
            }
        }
        self.reveal_pick();
    }

    /// Up and Down in the emoji grid, and Page Up and Page Down by `lines`: the cell in the
    /// same column of the line that many above or below, or the nearest one of a shorter line,
    /// stopping at the first and the last line.
    pub fn step_line(self, down: bool, lines: usize) {
        let target = self.emoji_layout.with_untracked(|l| {
            let at = self
                .emoji_pick
                .get_untracked()
                .and_then(|p| l.order.iter().position(|i| *i == p))?;
            let (line, column) = l.spots[at];
            let last = l.spots.last()?.0;
            let line = if down {
                (line + lines).min(last)
            } else {
                line.saturating_sub(lines)
            };
            l.spots
                .iter()
                .enumerate()
                .filter(|(_, (ln, _))| *ln == line)
                .min_by_key(|(_, (_, c))| c.abs_diff(column) * 2 + usize::from(*c > column))
                .map(|(i, _)| l.order[i])
        });
        if let Some(target) = target {
            self.emoji_pick.set(Some(target));
            self.reveal_pick();
        }
    }

    /// Tab and Shift+Tab: the first item of the next or the previous section, wrapping round.
    pub fn step_section(self, forward: bool) {
        fn next(starts: &[usize], at: Option<usize>, forward: bool) -> Option<usize> {
            let n = starts.len();
            if n == 0 {
                return None;
            }
            let to = match at.map(|at| starts.iter().rposition(|s| *s <= at).unwrap_or(0)) {
                Some(current) if forward => (current + 1) % n,
                Some(current) => (current + n - 1) % n,
                None if forward => 0,
                None => n - 1,
            };
            Some(starts[to])
        }
        match self.mode.get_untracked() {
            Mode::Root => {
                let pick = self.layout.with_untracked(|l| {
                    let at = match self.root_pick.get_untracked() {
                        Some(RootPick::Row(r)) => l.order.iter().position(|o| *o == r),
                        _ => None,
                    };
                    next(&l.starts, at, forward).map(|s| l.order[s])
                });
                if let Some(r) = pick {
                    self.root_pick.set(Some(RootPick::Row(r)));
                }
            }
            Mode::Emoji => {
                let pick = self.emoji_layout.with_untracked(|l| {
                    let at = self
                        .emoji_pick
                        .get_untracked()
                        .and_then(|p| l.order.iter().position(|i| *i == p));
                    next(&l.starts, at, forward).map(|s| l.order[s])
                });
                self.emoji_pick.set(pick);
            }
            Mode::Clipboard => {
                let pick = self.clip_layout.with_untracked(|l| {
                    let at = self
                        .clip_pick
                        .get_untracked()
                        .and_then(|p| l.order.iter().position(|i| *i == p));
                    next(&l.starts, at, forward).map(|s| l.order[s])
                });
                self.clip_pick.set(pick);
            }
        }
        self.reveal_pick();
    }

    /// Alt+Left and Alt+Right in the clipboard history: the previous or the next kind of entry
    /// to show, wrapping round.
    pub fn step_filter(self, delta: isize) {
        let all = ClipFilter::ALL;
        let at = all
            .iter()
            .position(|f| *f == self.clip_filter.get_untracked())
            .unwrap_or(0);
        let next = (at as isize + delta).rem_euclid(all.len() as isize) as usize;
        self.clip_filter.set(all[next]);
        self.select_first();
    }

    /// Selects an emoji from its category's tab: the category's first.
    pub fn show_category(self, category: usize) {
        let first = self.emoji_layout.with_untracked(|l| {
            l.starts
                .iter()
                .map(|s| l.order[*s])
                .find(|i| super::emoji_data::EMOJIS[*i].category == category)
        });
        if let Some(first) = first {
            self.emoji_pick.set(Some(first));
            self.reveal_pick();
        }
    }

    /// Scrolls the current list the least that brings the selection, and the heading of a
    /// section it starts, wholly into view.
    pub fn reveal_pick(self) {
        let span = match self.mode.get_untracked() {
            Mode::Root => match self.root_pick.get_untracked() {
                Some(RootPick::Row(r)) => self.layout.with_untracked(|l| {
                    let y = l.rows[r].as_ref()?.y;
                    let first = l.starts.iter().any(|s| l.order.get(*s) == Some(&r));
                    Some((if first { y - HEAD } else { y }, y + ROW))
                }),
                _ => None,
            },
            Mode::Emoji => self.emoji_pick.get_untracked().and_then(|p| {
                self.emoji_layout.with_untracked(|l| {
                    let (_, y) = l.cells[p]?;
                    let at = l.order.iter().position(|i| *i == p)?;
                    let first_line = l.starts.iter().any(|s| l.spots[*s].0 == l.spots[at].0);
                    Some((if first_line { y - EMOJI_HEAD } else { y }, y + PITCH))
                })
            }),
            Mode::Clipboard => self.clip_pick.get_untracked().and_then(|p| {
                self.clip_layout.with_untracked(|l| {
                    let y = l.place(p)?.y;
                    let first = l.starts.iter().any(|s| l.order.get(*s) == Some(&p));
                    Some((if first { y - HEAD } else { y }, y + ROW))
                })
            }),
        };
        if let Some((top, bottom)) = span {
            reveal(self.scroller(), top, bottom);
        }
    }
}

/// Scrolls `scroller` the least that shows the span from `top` to `bottom`, in CSS pixels.
fn reveal(scroller: NodeRef, top: f32, bottom: f32) {
    let (scale, position) = (scroller.scale(), scroller.scroll_position());
    let (offset, port) = (
        position.offset.y.0 / scale,
        position.scrollport.height.0 / scale,
    );
    let target = if top < offset {
        top
    } else if bottom > offset + port {
        bottom - port
    } else {
        return;
    };
    let offset = Point::new(DevicePx(0.0), DevicePx(target.max(0.0) * scale));
    scroller.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
}
