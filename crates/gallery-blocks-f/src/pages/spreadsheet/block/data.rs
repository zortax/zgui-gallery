//! The workbook the sheet opens with: a studio's operating budget, the headcount plan its salary
//! line comes from, and the assumptions both of them grow by.

use std::collections::HashMap;

use super::addr::Addr;
use super::model::{Align, Cell, DEFAULT_WIDTH, Fill, NumberKind, SheetData, Style, Widths};

const P: Style = Style::PLAIN;
const TITLE: Style = P.bold();
const NOTE: Style = P.italic();
const HEAD: Style = P.bold().fill(Fill::Grey);
const HEAD_C: Style = HEAD.align(Align::Center);
const USD: Style = P.format(NumberKind::Currency, 0);
const PCT: Style = P.format(NumberKind::Percent, 1);
const INT: Style = P.format(NumberKind::Number, 0);

/// Writes a sheet cell by cell.
struct Sheet {
    cells: HashMap<Addr, Cell>,
    widths: Widths,
}

impl Sheet {
    fn new() -> Self {
        Self {
            cells: HashMap::new(),
            widths: [DEFAULT_WIDTH; 26],
        }
    }

    fn cell(mut self, at: &str, input: &str, style: Style) -> Self {
        if let Some(at) = Addr::parse(at) {
            let input = input.to_owned();
            self.cells.insert(at, Cell { input, style });
        }
        self
    }

    /// A row of cells from column `A` rightwards, all in one style.
    fn row(mut self, row: u32, inputs: &[&str], style: Style) -> Self {
        for (col, input) in inputs.iter().enumerate() {
            self = self.cell(
                &format!("{}{row}", char::from(b'A' + col as u8)),
                input,
                style,
            );
        }
        self
    }

    fn width(mut self, col: char, width: f32) -> Self {
        self.widths[usize::from(col as u8 - b'A')] = width;
        self
    }

    fn done(self, name: &str) -> (SheetData, Widths) {
        let name = name.to_owned();
        let cells = self.cells;
        (SheetData { name, cells }, self.widths)
    }

    /// A budget line: its label, four quarters, and the year's total, average and share of
    /// revenue as formulas.
    fn line(self, row: u32, label: &str, style: Style, quarters: [&str; 4]) -> Self {
        let [q1, q2, q3, q4] = quarters;
        // The label shares the line's weight and fill, and none of its number format.
        let label_style = Style {
            bold: style.bold,
            fill: style.fill,
            ..P
        };
        self.cell(&format!("A{row}"), label, label_style)
            .cell(&format!("B{row}"), q1, style)
            .cell(&format!("C{row}"), q2, style)
            .cell(&format!("D{row}"), q3, style)
            .cell(&format!("E{row}"), q4, style)
            .cell(
                &format!("F{row}"),
                &format!("=SUM(B{row}:E{row})"),
                style.bold(),
            )
            .cell(&format!("G{row}"), &format!("=AVG(B{row}:E{row})"), style)
            .cell(&format!("H{row}"), &format!("=F{row}/$F$9"), PCT)
    }
}

/// Every sheet with its column widths, in tab order.
pub fn workbook() -> Vec<(SheetData, Widths)> {
    vec![budget(), headcount(), assumptions()]
}

fn budget() -> (SheetData, Widths) {
    Sheet::new()
        .width('A', 208.0)
        .width('B', 116.0)
        .width('C', 116.0)
        .width('D', 116.0)
        .width('E', 116.0)
        .width('F', 124.0)
        .width('G', 116.0)
        .width('H', 84.0)
        .cell("A1", "FY2026 Operating Budget", TITLE)
        .cell(
            "A2",
            "Northwind Studio · USD · quarters end Mar, Jun, Sep, Dec",
            NOTE,
        )
        .row(
            4,
            &[
                "Line item",
                "Q1 FY26",
                "Q2 FY26",
                "Q3 FY26",
                "Q4 FY26",
                "FY total",
                "Avg / qtr",
                "% of rev",
            ],
            HEAD_C,
        )
        .cell("A4", "Line item", HEAD)
        .cell("A5", "Revenue", P.bold())
        .line(
            6,
            "Subscriptions",
            USD,
            [
                "812400",
                "=B6*(1+Assumptions!$B$4)",
                "=C6*(1+Assumptions!$B$4)",
                "=D6*(1+Assumptions!$B$4)",
            ],
        )
        .line(
            7,
            "Professional services",
            USD,
            ["146200", "158400", "139900", "171300"],
        )
        .line(
            8,
            "Marketplace fees",
            USD,
            ["52400", "57900", "63100", "70800"],
        )
        .line(
            9,
            "Total revenue",
            USD.bold().fill(Fill::Green),
            ["=SUM(B6:B8)", "=SUM(C6:C8)", "=SUM(D6:D8)", "=SUM(E6:E8)"],
        )
        .cell("A11", "Operating expenses", P.bold())
        .line(
            12,
            "Salaries & benefits",
            USD,
            [
                "=Headcount!G11",
                "=Headcount!H11",
                "=Headcount!I11",
                "=Headcount!J11",
            ],
        )
        .line(13, "Contractors", USD, ["48000", "52500", "36000", "34500"])
        .line(
            14,
            "Cloud infrastructure",
            USD,
            [
                "61400",
                "=B14*(1+Assumptions!$B$6)",
                "=C14*(1+Assumptions!$B$6)",
                "=D14*(1+Assumptions!$B$6)",
            ],
        )
        .line(
            15,
            "Software & tools",
            USD,
            ["18600", "18600", "19800", "19800"],
        )
        .line(
            16,
            "Marketing & events",
            USD,
            ["72500", "64000", "58500", "96000"],
        )
        .line(
            17,
            "Office & facilities",
            USD,
            ["41600", "41600", "41600", "41600"],
        )
        .line(18, "Travel", USD, ["12800", "17200", "9100", "21400"])
        .line(
            19,
            "Total expenses",
            USD.bold().fill(Fill::Red),
            [
                "=SUM(B12:B18)",
                "=SUM(C12:C18)",
                "=SUM(D12:D18)",
                "=SUM(E12:E18)",
            ],
        )
        .line(
            21,
            "Operating income",
            USD.bold(),
            ["=B9-B19", "=C9-C19", "=D9-D19", "=E9-E19"],
        )
        .cell("A22", "Operating margin", NOTE)
        .cell("B22", "=B21/B9", PCT.italic())
        .cell("C22", "=C21/C9", PCT.italic())
        .cell("D22", "=D21/D9", PCT.italic())
        .cell("E22", "=E21/E9", PCT.italic())
        .cell("F22", "=F21/F9", PCT.italic().bold())
        .line(
            23,
            "Income tax",
            USD,
            [
                "=MAX(0,B21*Assumptions!$B$7)",
                "=MAX(0,C21*Assumptions!$B$7)",
                "=MAX(0,D21*Assumptions!$B$7)",
                "=MAX(0,E21*Assumptions!$B$7)",
            ],
        )
        .line(
            24,
            "Net income",
            USD.bold().fill(Fill::Blue),
            ["=B21-B23", "=C21-C23", "=D21-D23", "=E21-E23"],
        )
        .cell("A26", "Headcount, end of quarter", P)
        .cell("B26", "=Headcount!B11", INT)
        .cell("C26", "=Headcount!C11", INT)
        .cell("D26", "=Headcount!D11", INT)
        .cell("E26", "=Headcount!E11", INT)
        .cell("G26", "=AVG(B26:E26)", P.format(NumberKind::Number, 1))
        .cell("A27", "Revenue per head", P)
        .cell("B27", "=B9/B26", USD)
        .cell("C27", "=C9/C26", USD)
        .cell("D27", "=D9/D26", USD)
        .cell("E27", "=E9/E26", USD)
        .cell("F27", "=F9/G26", USD.bold())
        .cell("A29", "Notes", P.bold())
        .cell(
            "A30",
            "Q3 services dip: the Atlas migration freeze pauses new engagements for six weeks.",
            NOTE,
        )
        .cell(
            "A31",
            "Q4 marketing includes the Lisbon customer summit, November 12–14.",
            NOTE,
        )
        .done("Budget")
}

fn headcount() -> (SheetData, Widths) {
    let teams = [
        (5, "Engineering", ["9", "10", "11", "12"], "142000"),
        (6, "Design", ["2", "2", "3", "3"], "118000"),
        (7, "Product", ["2", "2", "2", "2"], "136000"),
        (8, "Sales", ["3", "3", "4", "4"], "96000"),
        (9, "Customer success", ["2", "3", "3", "3"], "78000"),
        (10, "Operations", ["2", "2", "2", "2"], "88000"),
    ];
    let mut sheet = Sheet::new()
        .width('A', 168.0)
        .width('B', 64.0)
        .width('C', 64.0)
        .width('D', 64.0)
        .width('E', 64.0)
        .width('F', 104.0)
        .cell("A1", "Headcount plan", TITLE)
        .cell(
            "A2",
            "Quarterly cost = heads × salary ÷ 4 × (1 + benefits load)",
            NOTE,
        )
        .row(
            4,
            &[
                "Team",
                "Q1",
                "Q2",
                "Q3",
                "Q4",
                "Avg salary",
                "Q1 cost",
                "Q2 cost",
                "Q3 cost",
                "Q4 cost",
            ],
            HEAD_C,
        )
        .cell("A4", "Team", HEAD);
    for (row, team, heads, salary) in teams {
        sheet = sheet.cell(&format!("A{row}"), team, P);
        for (q, count) in heads.iter().enumerate() {
            let heads_col = char::from(b'B' + q as u8);
            let cost_col = char::from(b'G' + q as u8);
            let cost = format!("={heads_col}{row}*$F{row}/4*(1+Assumptions!$B$5)");
            sheet = sheet.cell(&format!("{heads_col}{row}"), count, INT).cell(
                &format!("{cost_col}{row}"),
                &cost,
                USD,
            );
        }
        sheet = sheet.cell(&format!("F{row}"), salary, USD);
    }
    sheet = sheet.cell("A11", "Total", P.bold().fill(Fill::Yellow));
    for col in ['B', 'C', 'D', 'E', 'G', 'H', 'I', 'J'] {
        let style = if col < 'F' { INT } else { USD };
        let sum = format!("=SUM({col}5:{col}10)");
        sheet = sheet.cell(&format!("{col}11"), &sum, style.bold().fill(Fill::Yellow));
    }
    sheet
        .cell("F11", "=AVG(F5:F10)", USD.bold().fill(Fill::Yellow))
        .cell(
            "A13",
            "Open roles: 2 senior engineers (Q2), product designer (Q3), account executive (Q3).",
            NOTE,
        )
        .done("Headcount")
}

fn assumptions() -> (SheetData, Widths) {
    Sheet::new()
        .width('A', 208.0)
        .width('C', 280.0)
        .cell("A1", "Planning assumptions", TITLE)
        .cell(
            "A2",
            "Change a driver here and every sheet that uses it recalculates.",
            NOTE,
        )
        .row(3, &["Driver", "Value", "Source"], HEAD)
        .row(
            4,
            &[
                "Subscription growth / qtr",
                "",
                "Board-approved plan, March 2026",
            ],
            P,
        )
        .cell("B4", "6.5%", PCT)
        .row(
            5,
            &["Benefits load", "", "Health, pension and payroll tax"],
            P,
        )
        .cell("B5", "22%", PCT)
        .row(
            6,
            &[
                "Cloud cost growth / qtr",
                "",
                "Usage-linked, committed-spend pricing",
            ],
            P,
        )
        .cell("B6", "4%", PCT)
        .row(7, &["Income tax rate", "", "Federal statutory rate"], P)
        .cell("B7", "21%", PCT)
        .row(8, &["EUR / USD", "1.08", "Budget rate for EU contracts"], P)
        .cell("B8", "1.08", P.format(NumberKind::Number, 2))
        .done("Assumptions")
}
