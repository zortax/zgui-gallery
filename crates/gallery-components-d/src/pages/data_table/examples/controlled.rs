use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Clone)]
struct Employee {
    id: u32,
    name: String,
    team: &'static str,
    city: &'static str,
}

fn employees() -> Vec<Employee> {
    const FIRST: [&str; 10] = [
        "Ada", "Grace", "Alan", "Edsger", "Barbara", "Donald", "Frances", "Ken", "Radia", "Linus",
    ];
    const LAST: [&str; 6] = [
        "Lovelace", "Hopper", "Turing", "Dijkstra", "Liskov", "Knuth",
    ];
    const TEAMS: [&str; 4] = ["Design", "Engineering", "Sales", "Support"];
    const CITIES: [&str; 5] = ["Berlin", "Lisbon", "London", "Toronto", "Tokyo"];
    (0..60)
        .map(|n| Employee {
            id: n,
            name: format!(
                "{} {}",
                FIRST[(n % 10) as usize],
                LAST[(n * 7 % 6) as usize]
            ),
            team: TEAMS[(n * 3 % 4) as usize],
            city: CITIES[((n * 3 + n / 7) % 5) as usize],
        })
        .collect()
}

type Model = RwSignal<Option<DataModel<Employee>>, LocalStorage>;

#[component]
pub fn DataTableControlled() -> impl IntoView {
    install_stylesheet(
        "example-data-table-controlled",
        include_str!("controlled.css"),
    );
    let rows = RwSignal::new_local(employees());
    // The table hands its model over as it is built; everything it does is a method on it.
    let model: Model = RwSignal::new_local(None);
    let query = RwSignal::new_local(String::new());
    let per_page = RwSignal::new_local("10".to_owned());
    let columns = vec![
        Column::new("name", "Name", |e: &Employee| e.name.clone())
            .sortable_by(|a: &Employee, b: &Employee| a.name.cmp(&b.name)),
        Column::new("team", "Team", |e: &Employee| e.team.to_owned())
            .sortable_by(|a: &Employee, b: &Employee| a.team.cmp(b.team)),
        Column::new("city", "City", |e: &Employee| e.city.to_owned())
            .sortable_by(|a: &Employee, b: &Employee| a.city.cmp(b.city)),
    ];
    let with = move |act: &dyn Fn(DataModel<Employee>)| {
        if let Some(model) = model.get_untracked() {
            act(model);
        }
    };

    view! {
        column(class = "data-table-controlled") {
            row(class = "data-table-controlled__bar") {
                Input(
                    value = query,
                    placeholder = "Filter people…",
                    label = "Filter people",
                    class = "data-table-controlled__search",
                    on_change = UnsyncCallback::new(move |text: String| {
                        with(&|model| model.set_filter(text.clone()));
                    })
                )
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| with(&|model| model.set_all_selected(true))
                ) {
                    Lucide(icon = lucide::LIST_CHECKS)
                    "Select all"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| with(&|model| {
                        model.set_sort(SortState::default());
                        model.set_all_selected(false);
                    })
                ) {"Reset"}
                text(class = "data-table-controlled__label") {"Rows per page"}
                Select(
                    value = per_page,
                    on_change = UnsyncCallback::new(move |size: String| {
                        let size = size.parse().unwrap_or(10);
                        with(&|model| model.set_page_size(size));
                    })
                ) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Rows per page") {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "5") {"5"}
                        SelectItem(value = "10") {"10"}
                        SelectItem(value = "20") {"20"}
                    }
                }
            }
            DataTable(
                rows = rows,
                columns = columns,
                row_id = |e: &Employee| e.id.to_string(),
                label = "People",
                selectable = true,
                page_size = 10_usize,
                on_model = UnsyncCallback::new(move |handed: DataModel<Employee>| {
                    model.set(Some(handed));
                })
            )
        }
    }
}
