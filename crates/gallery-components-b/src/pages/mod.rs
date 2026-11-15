//! The page registry of this crate.

mod preview;

mod calendar;
mod checkbox;
mod combobox;
mod date_picker;
mod field;
mod form;
mod input;
mod input_group;
mod input_otp;
mod native_select;
mod radio_group;
mod select;
mod slider;
mod switch;
mod textarea;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "input",
            title: "Input",
            section: Section::Components,
            group: "Forms",
            summary: "A single-line text field.",
            keywords: &["text", "field", "textbox"],
            badge: None,
            render: input::render,
        },
        PageEntry {
            slug: "textarea",
            title: "Textarea",
            section: Section::Components,
            group: "Forms",
            summary: "A multi-line text field.",
            keywords: &["multiline", "text"],
            badge: None,
            render: textarea::render,
        },
        PageEntry {
            slug: "input-group",
            title: "Input Group",
            section: Section::Components,
            group: "Forms",
            summary: "A field with icons, text and buttons inside its frame.",
            keywords: &["addon", "prefix", "suffix"],
            badge: None,
            render: input_group::render,
        },
        PageEntry {
            slug: "input-otp",
            title: "Input OTP",
            section: Section::Components,
            group: "Forms",
            summary: "One box per character for one-time codes.",
            keywords: &["otp", "code", "pin", "2fa"],
            badge: None,
            render: input_otp::render,
        },
        PageEntry {
            slug: "field",
            title: "Field",
            section: Section::Components,
            group: "Forms",
            summary: "Labels, descriptions and errors arranged around a control.",
            keywords: &["fieldset", "legend", "form"],
            badge: None,
            render: field::render,
        },
        PageEntry {
            slug: "form",
            title: "Form",
            section: Section::Components,
            group: "Forms",
            summary: "Validated forms with messages and submission.",
            keywords: &["validation", "submit"],
            badge: None,
            render: form::render,
        },
        PageEntry {
            slug: "native-select",
            title: "Native Select",
            section: Section::Components,
            group: "Forms",
            summary: "A simple select with option groups.",
            keywords: &["dropdown", "options"],
            badge: None,
            render: native_select::render,
        },
        PageEntry {
            slug: "select",
            title: "Select",
            section: Section::Components,
            group: "Forms",
            summary: "Choose one value from a list in a popup.",
            keywords: &["dropdown", "picker", "options"],
            badge: None,
            render: select::render,
        },
        PageEntry {
            slug: "combobox",
            title: "Combobox",
            section: Section::Components,
            group: "Forms",
            summary: "Filter a list by typing and choose a value.",
            keywords: &["autocomplete", "search", "typeahead"],
            badge: None,
            render: combobox::render,
        },
        PageEntry {
            slug: "checkbox",
            title: "Checkbox",
            section: Section::Components,
            group: "Forms",
            summary: "A control that toggles between checked, unchecked and mixed.",
            keywords: &["check", "tick", "tristate"],
            badge: None,
            render: checkbox::render,
        },
        PageEntry {
            slug: "radio-group",
            title: "Radio Group",
            section: Section::Components,
            group: "Forms",
            summary: "One choice out of a set of options.",
            keywords: &["radio", "option"],
            badge: None,
            render: radio_group::render,
        },
        PageEntry {
            slug: "switch",
            title: "Switch",
            section: Section::Components,
            group: "Forms",
            summary: "A control that toggles between on and off.",
            keywords: &["toggle", "on", "off"],
            badge: None,
            render: switch::render,
        },
        PageEntry {
            slug: "slider",
            title: "Slider",
            section: Section::Components,
            group: "Forms",
            summary: "Choose a number within a range by dragging.",
            keywords: &["range", "volume"],
            badge: None,
            render: slider::render,
        },
        PageEntry {
            slug: "calendar",
            title: "Calendar",
            section: Section::Components,
            group: "Forms",
            summary: "A month grid for picking dates and ranges.",
            keywords: &["date", "month", "range"],
            badge: None,
            render: calendar::render,
        },
        PageEntry {
            slug: "date-picker",
            title: "Date Picker",
            section: Section::Components,
            group: "Forms",
            summary: "A date field that opens a calendar.",
            keywords: &["date", "calendar"],
            badge: None,
            render: date_picker::render,
        },
    ]
}
