use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Clone)]
struct Release {
    version: &'static str,
    date: (u16, u8, u8),
    downloads: u32,
    size_kb: u32,
}

const RELEASES: [Release; 6] = [
    Release {
        version: "0.1.0",
        date: (2025, 9, 2),
        downloads: 18_420,
        size_kb: 912,
    },
    Release {
        version: "0.2.0",
        date: (2025, 11, 14),
        downloads: 9_310,
        size_kb: 1_204,
    },
    Release {
        version: "0.2.1",
        date: (2025, 12, 1),
        downloads: 21_045,
        size_kb: 1_210,
    },
    Release {
        version: "0.3.0",
        date: (2026, 2, 20),
        downloads: 4_802,
        size_kb: 1_388,
    },
    Release {
        version: "0.10.0",
        date: (2026, 6, 9),
        downloads: 30_117,
        size_kb: 1_650,
    },
    Release {
        version: "0.10.1",
        date: (2026, 7, 1),
        downloads: 2_250,
        size_kb: 1_652,
    },
];

/// "0.10.0" sorts after "0.3.0" when compared as numbers.
fn semver(version: &str) -> Vec<u32> {
    version
        .split('.')
        .filter_map(|part| part.parse().ok())
        .collect()
}

#[component]
pub fn DataTableSorting() -> impl IntoView {
    install_stylesheet("example-data-table-sorting", include_str!("sorting.css"));
    let rows = RwSignal::new_local(RELEASES.to_vec());
    let columns = vec![
        Column::new("version", "Version", |r: &Release| r.version.to_owned())
            .sortable_by(|a: &Release, b: &Release| semver(a.version).cmp(&semver(b.version))),
        Column::new("date", "Released", |r: &Release| {
            format!("{}-{:02}-{:02}", r.date.0, r.date.1, r.date.2)
        })
        .sortable_by(|a: &Release, b: &Release| a.date.cmp(&b.date)),
        Column::new("downloads", "Downloads", |r: &Release| grouped(r.downloads))
            .aligned(CellAlign::End)
            .sortable_by(|a: &Release, b: &Release| a.downloads.cmp(&b.downloads)),
        // Not sortable: the header is plain text, but its width can still be dragged.
        Column::new("size", "Size", |r: &Release| {
            format!("{} KB", grouped(r.size_kb))
        })
        .aligned(CellAlign::End)
        .sized("120px"),
    ];

    view! {
        DataTable(
            rows = rows,
            columns = columns,
            row_id = |r: &Release| r.version.to_owned(),
            label = "Releases",
            class = "data-table-sorting"
        )
    }
}

/// `18420` as `18,420`.
fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
