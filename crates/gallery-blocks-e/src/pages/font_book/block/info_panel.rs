use zgui::prelude::*;
use zgui::{component, view};

use super::about_card::AboutCardProps;
use super::book::Book;
use super::feature_card::FeatureCardProps;
use super::figures_card::FiguresCardProps;

/// What the selected family is: who made it and how it is licensed, the OpenType features it
/// has, and whether its figures line up. Three cards of one height whatever the family.
#[component]
pub fn InfoPanel(book: Book) -> impl IntoView {
    view! {
        row(class = "fb-info", a11y:role = {Role::Region}, a11y:label = "Family information") {
            AboutCard(book = book)
            FeatureCard(book = book)
            FiguresCard(book = book)
        }
    }
}
