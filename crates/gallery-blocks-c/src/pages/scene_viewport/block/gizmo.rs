use zgui::prelude::*;
use zgui::{component, view};

use super::camera::{View, dot};
use super::editor::Editor;

/// How far from the gizmo's centre an axis reaches, in CSS pixels.
const REACH: f64 = 30.0;
/// The gizmo's box is this square; its centre is the origin.
const SIZE: f64 = 84.0;

/// One end of an axis: which way it points in the world, its letter and the view a click on it
/// goes to.
struct Axis {
    toward: [f64; 3],
    letter: &'static str,
    key: &'static str,
    view: View,
    positive: bool,
}

const AXES: [Axis; 6] = [
    Axis {
        toward: [1.0, 0.0, 0.0],
        letter: "X",
        key: "x",
        view: View::Right,
        positive: true,
    },
    Axis {
        toward: [0.0, 1.0, 0.0],
        letter: "Y",
        key: "y",
        view: View::Top,
        positive: true,
    },
    Axis {
        toward: [0.0, 0.0, 1.0],
        letter: "Z",
        key: "z",
        view: View::Front,
        positive: true,
    },
    Axis {
        toward: [-1.0, 0.0, 0.0],
        letter: "",
        key: "x",
        view: View::Left,
        positive: false,
    },
    Axis {
        toward: [0.0, -1.0, 0.0],
        letter: "",
        key: "y",
        view: View::Bottom,
        positive: false,
    },
    Axis {
        toward: [0.0, 0.0, -1.0],
        letter: "",
        key: "z",
        view: View::Back,
        positive: false,
    },
];

/// The navigation gizmo in the viewport's corner: the world's axes as the camera sees them. A
/// click on an axis flies to the view along it. The axes are placed with transforms alone, so
/// an orbit moves them without laying anything out.
#[component]
pub fn Gizmo(editor: Editor) -> impl IntoView {
    let parts = AXES
        .iter()
        .map(|axis| {
            let toward = axis.toward;
            // Where the axis's end lands on screen, and how far it points at the viewer.
            let at = move || {
                let camera = editor.camera.get();
                let (right, up) = camera.axes();
                (
                    dot(toward, right),
                    -dot(toward, up),
                    dot(toward, camera.back()),
                )
            };
            let line = move || {
                let (x, y, _) = at();
                let length = x.hypot(y) * REACH;
                Some(format!(
                    "translate({c}px, {c}px) rotate({}rad) scaleX({})",
                    y.atan2(x),
                    length.max(0.01),
                    c = SIZE / 2.0,
                ))
            };
            let ball = move || {
                let (x, y, _) = at();
                Some(format!(
                    "translate({}px, {}px)",
                    SIZE / 2.0 + x * REACH,
                    SIZE / 2.0 + y * REACH
                ))
            };
            // Nearer ends are drawn over further ones.
            let depth = move || Some(format!("{}", (at().2 * 10.0).round() as i32 + 20));
            let view = axis.view;
            let label = format!("{} view", view.label());
            let positive = axis.positive;
            let end = if positive { "positive" } else { "negative" };
            let stem = positive.then(|| {
                view! { box(class = "sv-gizmo__line", style:transform = line) }.into_view()
            });
            view! {
                box(
                    class = "sv-gizmo__axis",
                    attr:data-axis = axis.key,
                    attr:data-end = end,
                    style:z-index = depth
                ) {
                    {stem}
                    control(
                        class = "sv-gizmo__ball",
                        // The number keys reach the same views.
                        tabindex = Focus::Programmatic,
                        style:transform = ball,
                        a11y:label = label,
                        on:pointer_down:stop = move |_| {},
                        on:click:stop = move |_| editor.view(view)
                    ) {
                        text(class = "sv-gizmo__letter") {{axis.letter}}
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        box(class = "sv-gizmo", a11y:role = {Role::Group}, a11y:label = "Navigation") {
            box(class = "sv-gizmo__disc") {}
            {parts}
        }
    }
}
