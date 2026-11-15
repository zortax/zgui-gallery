use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("shipping.css");

/// A rule that only asks for something to be there.
fn required(value: RwSignal<String, LocalStorage>, message: &'static str) -> Validator {
    Validator::new(move || {
        value
            .with(|v| v.trim().is_empty())
            .then(|| message.to_owned())
    })
}

#[component]
pub fn FormShipping() -> impl IntoView {
    install_stylesheet("example-form-shipping", CSS);
    let name = RwSignal::new_local(String::new());
    let street = RwSignal::new_local(String::new());
    let city = RwSignal::new_local(String::new());
    let postcode = RwSignal::new_local(String::new());
    let country = RwSignal::new_local(String::from("gb"));
    let notes = RwSignal::new_local(String::new());
    let saved = RwSignal::new_local(false);

    let postcode_rule = Validator::new(move || {
        let code = postcode.get();
        let digits = code.chars().filter(char::is_ascii_digit).count();
        match country.get().as_str() {
            _ if code.trim().is_empty() => Some("Enter a postcode.".to_owned()),
            "us" if digits != 5 => Some("A ZIP code has five digits.".to_owned()),
            "de" | "fr" if digits != 5 => Some("A postcode here has five digits.".to_owned()),
            _ => None,
        }
    });
    let notes_rule = Validator::new(move || {
        let long = notes.with(|n| n.chars().count()) > 200;
        long.then(|| "Keep it under 200 characters.".to_owned())
    });

    view! {
        Form(on_submit = UnsyncCallback::new(move |()| saved.set(true)), class = "shipping") {
            FormField(name = "name", validate = required(name, "Enter the recipient's name.")) {
                FormItem {
                    FormLabel {"Full name"}
                    TextInput(value = name, placeholder = "Ada Lovelace")
                    FormMessage()
                }
            }
            FormField(name = "street", validate = required(street, "Enter a street address.")) {
                FormItem {
                    FormLabel {"Street address"}
                    TextInput(value = street, placeholder = "12 Analytical Row")
                    FormMessage()
                }
            }
            row(class = "shipping__row") {
                FormField(
                    name = "city",
                    validate = required(city, "Enter a city."),
                    class = "cell"
                ) {
                    FormItem {
                        FormLabel {"City"}
                        TextInput(value = city, placeholder = "London")
                        FormMessage()
                    }
                }
                FormField(name = "postcode", validate = postcode_rule, class = "cell") {
                    FormItem {
                        FormLabel {"Postcode"}
                        TextInput(value = postcode, placeholder = "N1 9GU")
                        FormMessage()
                    }
                }
            }
            FormField(name = "country") {
                FormItem {
                    FormLabel {"Country"}
                    NativeSelect(value = country, a11y:label = "Country") {
                        NativeSelectOption(value = "gb") {"United Kingdom"}
                        NativeSelectOption(value = "ie") {"Ireland"}
                        NativeSelectOption(value = "fr") {"France"}
                        NativeSelectOption(value = "de") {"Germany"}
                        NativeSelectOption(value = "us") {"United States"}
                    }
                    FormDescription {"Postcode rules follow the country."}
                }
            }
            FormField(name = "notes", validate = notes_rule) {
                FormItem {
                    FormLabel {"Delivery instructions"}
                    NotesInput(value = notes)
                    FormDescription {"Optional. Where to leave the parcel if you're out."}
                    FormMessage()
                }
            }
            row(class = "shipping__actions") {
                FormSubmit {"Save address"}
                if move || saved.get() {
                    row(class = "shipping__saved") {
                        Lucide(icon = lucide::TRUCK, size = IconSize::Sm)
                        text {{move || format!("Shipping to {}, {}", street.get(), city.get())}}
                    }
                } else {}
            }
        }
    }
}

/// An Input that joins the FormField around it.
#[component]
fn TextInput(value: RwSignal<String, LocalStorage>, placeholder: &'static str) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Input(
            value = value,
            placeholder = placeholder,
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}

/// A Textarea that joins the FormField around it. Enter adds a line instead of submitting.
#[component]
fn NotesInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Textarea(
            value = value,
            placeholder = "Leave it with the neighbour at number 14.",
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}
