use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::prefs::{PreferencesStoreFields, bind, use_preferences};

/// The longest bio the profile takes.
const BIO_LIMIT: usize = 160;

/// Name, handle, email and bio, and a photo.
#[component]
pub fn ProfilePane() -> impl IntoView {
    let prefs = use_preferences();
    let toasts = use_toaster();
    let initials = move || {
        prefs
            .name()
            .get()
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .collect::<String>()
    };
    let bio_length = move || prefs.bio().with(|bio| bio.chars().count());
    let over_limit = move || bio_length() > BIO_LIMIT;
    let save = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Profile updated")
                    .description("Your changes are visible to your team.")
                    .kind(ToastKind::Success),
            );
        }
    };

    view! {
        SettingsGroup {
            SettingsGroupLabel {"Profile"}
            SettingsGroupDescription {"This is how others see you across Acme."}
            row(class = "prefs-photo") {
                Avatar(size = AvatarSize::Lg, label = "Profile photo") {
                    AvatarFallback {{initials}}
                }
                column(class = "prefs-photo__text") {
                    text(class = "prefs-photo__title") {"Profile photo"}
                    text(class = "prefs-photo__hint") {"JPG, GIF or PNG. 1 MB at most."}
                }
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::UPLOAD, size = IconSize::Sm)
                    text {"Upload"}
                }
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {"Remove"}
            }
            SettingsItem(
                label = "Display name",
                description = "Shown on your profile and in emails."
            ) {
                Input(
                    value = bind(prefs.name()),
                    class = "prefs-control",
                    {..use_settings_item_attrs()}
                )
            }
            SettingsItem(label = "Username", description = "Your profile lives at this address.") {
                InputGroup(class = "prefs-control") {
                    InputGroupAddon { InputGroupText {"acme.dev/"} }
                    InputGroupInput(value = bind(prefs.username()), {..use_settings_item_attrs()})
                }
            }
            SettingsItem(label = "Email", description = "Only verified addresses can be chosen.") {
                Select(value = bind(prefs.email())) {
                    SelectTrigger(class = "prefs-control", {..use_settings_item_attrs()}) {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "sofia@acme.dev") {"sofia@acme.dev"}
                        SelectItem(value = "sofia.davis@gmail.com") {"sofia.davis@gmail.com"}
                        SelectItem(value = "s.davis@studio.example") {"s.davis@studio.example"}
                    }
                }
            }
            SettingsItem(label = "Bio", description = "A sentence or two about yourself.") {
                column(class = "prefs-bio") {
                    Textarea(
                        value = bind(prefs.bio()),
                        class = "prefs-control prefs-bio__box",
                        invalid = Signal::derive_local(over_limit),
                        {..use_settings_item_attrs()}
                    )
                    text(
                        class = "prefs-bio__count",
                        attr:data-over = move || over_limit().then(|| "true".to_owned())
                    ) {{move || format!("{} / {BIO_LIMIT}", bio_length())}}
                }
            }
        }
        row(class = "prefs-actions") {
            Button(variant = ButtonVariant::Outline) {"Cancel"}
            Button(on:click = save) {"Save changes"}
        }
    }
}
