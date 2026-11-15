//! The Reactivity & state page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::async_work::AsyncPrimesProps;
use examples::binding::BindingPathsProps;
use examples::conditional::ConditionalBranchProps;
use examples::context::ContextAccentProps;
use examples::dynamic::DynamicViewsProps;
use examples::effects::EffectAutoscrollProps;
use examples::holes::HolesAndSnapshotsProps;
use examples::keyed_list::KeyedListProps;
use examples::memo::MemoQuartersProps;
use examples::signals::SignalBasicsProps;
use examples::stopwatch::StoredStopwatchProps;
use examples::store::StoreMixerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Reactivity & state",
            lead = "Components run once. Signals hold changing state, and writing one updates \
                    only the parts of the view that read it.",
            trail = vec!["Getting started"],
            crates = vec!["zgui::reactive", "zgui::view", "zgui-ui-primitives::state"]
        ) {
            Section(
                title = "Signals",
                description = "Reactive values that track their readers."
            ) {
                Prose(text = "A component body runs **once**, so anything that changes later \
                              lives in a signal. `RwSignal::new(0)` returns one handle for \
                              reading and writing. `signal(0)` returns a separate reader and \
                              writer. Both are `Copy`.")
                Example(
                    title = "Reading and writing",
                    description = "Two signals and a derived closure. Each badge updates only \
                                   when a signal it reads changes.",
                    files = sources!["examples/signals.rs"]
                ) {
                    SignalBasics()
                }
                RefTable(
                    columns = "minmax(150px, auto) 1fr",
                    head = &["Method", "What it does"],
                    rows = SIGNAL_METHODS,
                    label = "Signal methods"
                )
                Callout(kind = CalloutKind::Note, title = "Writes coalesce") {
                    Prose(text = "Readers update once per frame, so several writes in one \
                                  listener cause a single update and there is no `batch`. Use \
                                  `RwSignal::new_local` for values that aren't `Send`, such as \
                                  node handles, `Rc`s and views.")
                }
            }
            Section(
                title = "Holes and snapshots",
                description = "Closures update, plain values don't."
            ) {
                Prose(text = "A closure in a view is a **reactive hole**. It runs again whenever \
                              a signal it read changes and updates only that text or attribute. \
                              A value read outside a closure is a snapshot and never updates. \
                              Both compile, so a missing `move ||` is the most common reactive \
                              bug.")
                Example(
                    title = "Snapshot and hole",
                    description = "The left value is read once. The right one and its class \
                                   toggle are closures.",
                    files = sources!["examples/holes.rs", "examples/holes.css"]
                ) {
                    HolesAndSnapshots()
                }
                Prose(text = "Attributes work the same way. `class = …` is fixed, while \
                              `class:name`, `style:`, `var:`, `attr:` and `a11y:` accept closures \
                              or signals. `style:`, `var:` and `attr:` closures return \
                              `Option<String>`, where `None` removes the value.")
            }
            Section(
                title = "Derived state",
                description = "Closures for cheap values, memos for expensive or shared ones."
            ) {
                Prose(text = "Start with a plain closure. Use `Memo::new` when the work is \
                              expensive and read in several places, or when the input changes \
                              often but the result rarely does. A memo notifies its readers only \
                              when its result changes.")
                Example(
                    title = "Memo",
                    description = "Drag the slider. The left hole runs on every move, the right \
                                   one only when the quarter changes.",
                    files = sources!["examples/memo.rs", "examples/memo.css"]
                ) {
                    MemoQuarters()
                }
                Prose(text = "A `Signal<T>` prop accepts a constant, a signal, a memo or \
                              `Signal::derive(closure)`. `Memo<T>` needs \
                              `T: PartialEq + Send + Sync`. For values that aren't `Send`, use \
                              `Signal::derive_local`.")
            }
            Section(
                title = "Stored values",
                description = "Untracked state such as handles and counters."
            ) {
                Prose(text = "`StoredValue` holds a value without tracking. It is freed with its \
                              owner like a signal. Its methods are named `get_value`, \
                              `set_value` and `update_value`, which makes a stored value read \
                              in a hole (and never updating) easy to spot.")
                Example(
                    title = "Timer handle",
                    description = "The interval handle is kept in a stored value. Setting it to \
                                   None drops the handle and cancels the timer.",
                    files = sources!["examples/stopwatch.rs", "examples/stopwatch.css"]
                ) {
                    StoredStopwatch()
                }
                Callout(kind = CalloutKind::Warning, title = "Don't animate with timers") {
                    Prose(text = "Use CSS transitions and keyframes, or `request_frame`.")
                }
            }
            Section(
                title = "Stores and fields",
                description = "Struct state with per-field subscriptions."
            ) {
                Prose(text = "A signal holding a struct notifies every reader when any field \
                              changes. `#[derive(Store)]` gives each field its own subscription. \
                              With `#[derive(Patch)]`, `store.patch(value)` notifies only the \
                              fields that changed. A component that needs one field can take a \
                              `Field<T>`.")
                Example(
                    title = "Store",
                    description = "Each row counts its updates. Mute music patches a single \
                                   field.",
                    files = sources!["examples/store.rs", "examples/store.css"]
                ) {
                    StoreMixer()
                }
                Callout(kind = CalloutKind::Warning) {
                    Prose(text = "A module that derives `Store` needs \
                                  `use zgui::reactive::store::reactive_stores;`, or the build \
                                  fails with `cannot find module or crate 'reactive_stores'`. \
                                  Reading the whole store subscribes to every field.")
                }
            }
            Section(
                title = "Lists",
                description = "Keyed lists keep rows across reorders."
            ) {
                Prose(text = "`for item in move || items.get(), key = |item: &Item| item.id { … }` \
                              builds rows for new keys, removes rows for missing keys and moves \
                              the rest along with their state. The collection must be a closure. \
                              Use a stable key, not the index.")
                Example(
                    title = "Reorder, add and remove",
                    description = "Vote on a few rows, then reverse, rotate or sort. The votes \
                                   stay with their rows.",
                    files = sources!["examples/keyed_list.rs", "examples/keyed_list.css"]
                ) {
                    KeyedList()
                }
                Prose(text = "Plain data captured from an item isn't refreshed when the item \
                              changes. Store changing data in a signal inside the item, or in \
                              state the row creates.")
            }
            Section(
                title = "Conditionals and dynamic views",
                description = "if for two branches, Dynamic for more."
            ) {
                Prose(text = "`if` takes a closure and rebuilds only when its result changes. A \
                              hidden branch is disposed of, including its signals and timers, \
                              and built fresh when shown again. There is no `else if`, so nest an \
                              `if` in the `else`.")
                Example(
                    title = "Branch state",
                    description = "Click a few times, then hide and show the panel.",
                    files = sources!["examples/conditional.rs", "examples/conditional.css"]
                ) {
                    ConditionalBranch()
                }
                Prose(text = "`Dynamic::new(move || …)` rebuilds its subtree when what it read \
                              changes. Use it for more than two branches.")
                Example(
                    title = "Dynamic",
                    description = "A toggle group picks which view Dynamic builds.",
                    files = sources!["examples/dynamic.rs", "examples/dynamic.css"]
                ) {
                    DynamicViews()
                }
            }
            Section(
                title = "Context",
                description = "Pass values down the tree."
            ) {
                Prose(text = "`provide_context(value)` stores a value, and `use_context::<T>()` \
                              or `expect_context::<T>()` finds the nearest one above. Values are \
                              keyed by type, so wrap them in a newtype. Lookups aren't reactive; \
                              put a signal in the context to share changing state. For values \
                              that aren't `Send`, use `provide_local_context` and \
                              `use_local_context`.")
                Example(
                    title = "Nested providers",
                    description = "The right panel overrides the accent from context.",
                    files = sources!["examples/context.rs", "examples/context.css"]
                ) {
                    ContextAccent()
                }
            }
            Section(
                title = "Effects",
                description = "Side effects outside the view."
            ) {
                Prose(text = "`RenderEffect::new(move |previous| …)` runs immediately and again \
                              when what it read changes. It lives as long as its handle, so move \
                              the handle into `on_cleanup_local`. Use effects for focus, \
                              scrolling, measuring and external resources. For derived values, \
                              use a closure or memo instead.")
                Example(
                    title = "Autoscroll",
                    description = "An effect scrolls to the newest message.",
                    files = sources!["examples/effects.rs", "examples/effects.css"]
                ) {
                    EffectAutoscroll()
                }
            }
            Section(
                title = "Controlled, writable and uncontrolled",
                description = "Who owns a component's value."
            ) {
                Prose(text = "zgui-ui components with a value take a `Binding<T>` prop \
                              (`checked`, `value`, `open`), a `default_*` prop and `on_change`. \
                              Without a binding, the component keeps its own state. With an \
                              `RwSignal<T, LocalStorage>`, it reads and writes your signal. With \
                              `Binding::controlled(read, write)`, it calls your writer and only \
                              changes when `read` does.")
                Example(
                    title = "Uncontrolled, writable and controlled",
                    description = "The controlled slider stops at 60.",
                    files = sources!["examples/binding.rs", "examples/binding.css"]
                ) {
                    BindingPaths()
                }
                Callout(kind = CalloutKind::Note) {
                    Prose(text = "A read-only `Signal` can't be passed as a `Binding`. Disable \
                                  the control instead. `on_change` is a regular prop, written \
                                  without `on:`.")
                }
            }
            Section(
                title = "Async work",
                description = "Await on the UI thread, compute on a worker."
            ) {
                Prose(text = "`spawn` and `spawn_local` run a future **on the UI thread**, so it \
                              can write signals after an `await`. Move CPU work to \
                              `blocking(closure)` and async I/O to `background(future)`. A task \
                              is cancelled when the scope that spawned it is disposed of. Newer \
                              requests don't cancel older ones, so check a ticket after the \
                              `await`.")
                Example(
                    title = "Background work",
                    description = "The sieve runs in `blocking()`. Press two limits quickly and \
                                   only the last result is shown.",
                    files = sources!["examples/async_work.rs", "examples/async_work.css"]
                ) {
                    AsyncPrimes()
                }
                RefTable(
                    columns = "minmax(150px, auto) 1fr",
                    head = &["Function", "Runs on"],
                    rows = TASKS,
                    label = "Where work runs"
                )
            }
        }
    }
}

const SIGNAL_METHODS: &[&[&str]] = &[
    &[
        "get()",
        "Clones the value out and subscribes the current hole, memo or effect.",
    ],
    &[
        "with(|v| …)",
        "Borrows the value and subscribes, without cloning.",
    ],
    &["set(v)", "Replaces the value and marks every reader."],
    &["update(|v| …)", "Mutates in place and marks every reader."],
    &[
        "get_untracked()",
        "Reads without subscribing. Every read has an `_untracked` form.",
    ],
    &[
        "try_get()",
        "Returns `None` instead of panicking once the owner was disposed of.",
    ],
];

const TASKS: &[&[&str]] = &[
    &[
        "spawn(future)",
        "The UI thread, at the next flush. May read and write signals.",
    ],
    &[
        "spawn_local(future)",
        "The same, for a future holding values that are not `Send`.",
    ],
    &[
        "background(future)",
        "The background executor. `Send` data only; await it from a UI task.",
    ],
    &[
        "blocking(closure)",
        "A worker that may block: parsing, decoding, synchronous drivers.",
    ],
    &[
        "ui().post(closure)",
        "Back on the UI thread at the next flush, from any thread.",
    ],
];
