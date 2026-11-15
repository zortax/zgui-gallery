use zgui::prelude::*;
use zgui::{component, view};

const SIZE: i32 = 5;

#[component]
pub fn KeyboardGrid() -> impl IntoView {
    install_stylesheet("example-a11y-keyboard", include_str!("keyboard.css"));
    let at = RwSignal::new((2_i32, 2_i32));
    let last = RwSignal::new(String::from("Click the board, then use the arrow keys"));

    // `on:key_down` goes to the focused element and bubbles. Read `key` for what a key means,
    // `modifiers` for the chord, and skip `repeat` for commands that should run once.
    let keys = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let step = if ev.modifiers.shift() { 2 } else { 1 };
        let moved = match &ev.key {
            Key::Named(NamedKey::ArrowLeft) => Some((-step, 0)),
            Key::Named(NamedKey::ArrowRight) => Some((step, 0)),
            Key::Named(NamedKey::ArrowUp) => Some((0, -step)),
            Key::Named(NamedKey::ArrowDown) => Some((0, step)),
            Key::Named(NamedKey::Home) if !ev.repeat => {
                at.set((0, 0));
                None
            }
            Key::Named(NamedKey::End) if !ev.repeat => {
                at.set((SIZE - 1, SIZE - 1));
                None
            }
            _ => None,
        };
        if let Some((dx, dy)) = moved {
            // Arrow keys are ours here: keep them from scrolling the page.
            ev.prevent_default();
            at.update(|(x, y)| {
                *x = (*x + dx).clamp(0, SIZE - 1);
                *y = (*y + dy).clamp(0, SIZE - 1);
            });
        }
        let mut chord = Vec::new();
        for (held, name) in [
            (ev.modifiers.control(), "Ctrl"),
            (ev.modifiers.alt(), "Alt"),
            (ev.modifiers.shift(), "Shift"),
            (ev.modifiers.meta(), "Meta"),
        ] {
            if held {
                chord.push(name);
            }
        }
        if !ev.key.is_modifier() {
            chord.push(ev.key.as_str().unwrap_or("?"));
        }
        last.set(chord.join(" + "));
    };

    view! {
        row(class = "keys") {
            box(
                class = "keys__board",
                tabindex = Focus::Sequential,
                a11y:role = Role::Application,
                a11y:label = "Move the marker with the arrow keys",
                on:key_down = keys
            ) {
                box(class = "keys__cells") {
                    {(0..SIZE * SIZE)
                        .map(|_| view! { box(class = "keys__cell") }.into_view())
                        .collect::<Vec<_>>()}
                }
                box(
                    class = "keys__marker",
                    style:transform = move || {
                        let (x, y) = at.get();
                        Some(format!("translate({}px, {}px)", x * 40, y * 40))
                    }
                )
            }
            column(class = "keys__help") {
                text(class = "keys__last") {{move || last.get()}}
                text {"Arrows move, Shift doubles the step."}
                text {"Home and End jump to the corners."}
                text {{move || format!("Position: {}, {}", at.get().0 + 1, at.get().1 + 1)}}
            }
        }
    }
}
