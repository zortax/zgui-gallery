//! The Layout page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::elements::LayoutElementsProps;
use examples::flexbox::FlexPlaygroundProps;
use examples::grid_areas::GridAreasProps;
use examples::min_width::MinWidthZeroProps;
use examples::overflow::ScrollContainersProps;
use examples::positioning::PositioningProps;
use examples::responsive::ResponsiveCardsProps;
use examples::sizing::SizingKeywordsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Layout",
            lead = "Standard CSS layout: the box model, flexbox, grid, sizing, positioning and \
                    overflow.",
            trail = vec!["Foundations"],
            crates = vec!["zgui::elements", "zgui::css"]
        ) {
            Section(
                title = "Container elements",
                description = "There is no `div`. Each container starts with a different display."
            ) {
                RefTable(
                    columns = "minmax(110px, auto) minmax(260px, auto) 1fr",
                    head = &["Element", "Default", "Use it for"],
                    rows = ELEMENTS,
                    code = 2_usize,
                    label = "Container elements"
                )
                Example(
                    title = "Default layouts",
                    description = "The same children in each element, with only a gap and a \
                                   height added.",
                    files = sources!["examples/elements.rs", "examples/elements.css"]
                ) {
                    LayoutElements()
                }
                Callout(kind = CalloutKind::Note) {
                    Prose(text = "`box` is a block, so `gap` has no effect; use `column` for a \
                                  stack with gaps. `box-sizing` defaults to `border-box`.")
                }
            }
            Section(title = "Flexbox") {
                Prose(text = "`spacer()` is a child with `flex: 1 1 auto` that takes up the \
                              remaining space.")
                Example(
                    title = "Flex playground",
                    description = "Each control sets one declaration on the container.",
                    files = sources!["examples/flexbox.rs", "examples/flexbox.css"]
                ) {
                    FlexPlayground()
                }
                CodeBlock(
                    code = SIDEBAR_CSS,
                    lang = Lang::Css,
                    title = "A fixed sidebar and a fluid main area"
                )
            }
            Section(
                title = "min-width: 0",
                description = "Why a flex item won't shrink, and the fix."
            ) {
                Prose(text = "A flex item can't shrink below its content's minimum size by \
                              default, so a long `nowrap` line overflows the row. Set \
                              `min-width: 0` on the item (`min-height: 0` in a column) so the \
                              text can truncate. In grids, use `minmax(0, 1fr)` instead of \
                              `1fr`.")
                Example(
                    title = "Truncation needs min-width: 0",
                    description = "Narrow the panels: only the second one truncates.",
                    files = sources!["examples/min_width.rs", "examples/min_width.css"]
                ) {
                    MinWidthZero()
                }
            }
            Section(title = "Grid") {
                Prose(text = "`grid-template-areas` names regions that children claim with \
                              `grid-area`. Changing the template rearranges the layout without \
                              touching the view.")
                Example(
                    title = "Template areas",
                    description = "Three arrangements of the same children.",
                    files = sources!["examples/grid_areas.rs", "examples/grid_areas.css"]
                ) {
                    GridAreas()
                }
            }
            Section(title = "Sizing") {
                Prose(text = "`min-content`, `max-content` and `fit-content` size a box from its \
                              content, `calc()` mixes units with `var()`, and `aspect-ratio` \
                              derives one dimension from the other.")
                Example(
                    title = "Keywords and ratios",
                    description = "Four width keywords, and three frames sized by aspect ratio.",
                    files = sources!["examples/sizing.rs", "examples/sizing.css"]
                ) {
                    SizingKeywords()
                }
            }
            Section(title = "Positioning") {
                Prose(text = "`position: absolute` places a box against the nearest positioned \
                              ancestor. `fixed` pins to the window and `sticky` sticks inside its \
                              scroll container. To escape a clipping or transformed ancestor, \
                              render through a `Portal`.")
                Example(
                    title = "Badges, a ribbon and layers",
                    description = "Absolutely positioned children, one clipped by \
                                   `overflow: hidden`, three ordered by `z-index`.",
                    files = sources!["examples/positioning.rs", "examples/positioning.css"]
                ) {
                    Positioning()
                }
            }
            Section(title = "Overflow and scrolling") {
                Prose(text = "`overflow: auto` or `scroll` makes a scroll container. The \
                              `scroll` element is a box with `overflow: auto`. A scroll container \
                              needs a bounded size: a `height`, or `min-height: 0` in a flex \
                              parent.")
                Prose(text = "`NodeRef::scroll_to` scrolls the nearest scrolling ancestor, and \
                              `observe_scroll` returns the offset as a signal.")
                Example(
                    title = "Visible, hidden and scrolling",
                    description = "Scroll the list or press a button. The sticky header shows \
                                   the offset.",
                    files = sources!["examples/overflow.rs", "examples/overflow.css"]
                ) {
                    ScrollContainers()
                }
                Callout(kind = CalloutKind::Tip, title = "Long lists") {
                    Prose(text = "For thousands of rows, use zgui-ui's `VirtualList`, which only \
                                  builds the visible rows.")
                    row(class = "doc-row") {
                        PageLink(to = "virtual-list") {"Virtual list"}
                        PageLink(to = "tools/icons") {"Icon browser"}
                    }
                }
            }
            Section(title = "Responsive layout") {
                Prose(text = "`@media` queries match the window: `min-width`, `max-width`, \
                              `height`, `aspect-ratio`, `resolution` and `prefers-color-scheme`. \
                              `@container` is not supported. To adapt to a box's own width, \
                              measure it with `NodeRef::observe_content_size()` and set a class \
                              from the result. The update lands in the same frame.")
                CodeBlock(code = MEDIA_CSS, lang = Lang::Css, title = "Window breakpoints")
                Example(
                    title = "A grid that follows its own width",
                    description = "Resize the frame to switch between one, two and three \
                                   columns.",
                    files = sources!["examples/responsive.rs", "examples/responsive.css"]
                ) {
                    ResponsiveCards()
                }
            }
        }
    }
}

const ELEMENTS: &[&[&str]] = &[
    &[
        "box",
        "display: block",
        "A generic container. Children stack and fill the width.",
    ],
    &[
        "row",
        "flex, flex-direction: row",
        "Children in a row.",
    ],
    &[
        "column",
        "flex, flex-direction: column",
        "Children in a column.",
    ],
    &[
        "stack",
        "flex, flex-direction: column",
        "Children layered on top of each other.",
    ],
    &[
        "spacer",
        "display: block; flex: 1 1 auto",
        "Fills the remaining space in a flex container.",
    ],
    &[
        "scroll",
        "display: block; overflow: auto",
        "A scrollable area.",
    ],
    &[
        "text, label",
        "display: inline",
        "Text. `label` labels another element.",
    ],
];

const SIDEBAR_CSS: &str = r#".shell {
    display: flex;
    height: 100%;
}

/* Never shrinks below its basis. */
.shell__sidebar {
    flex: 0 0 240px;
}

/* Takes the rest, and may shrink below its content so long lines truncate. */
.shell__main {
    flex: 1 1 auto;
    min-width: 0;
}"#;

const MEDIA_CSS: &str = r#".cards {
    display: grid;
    grid-template-columns: 1fr;
    gap: var(--zui-space-md);
}

@media (min-width: 720px) {
    .cards { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}

@media (min-width: 1100px) {
    .cards { grid-template-columns: repeat(3, minmax(0, 1fr)); }
}"#;
