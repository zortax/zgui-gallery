use super::data::{Category, FieldKind, ITEMS, ItemSpec, VaultId};

/// One item as it is now. What never changes (its kind, its fields' labels, its vault) stays in
/// the static [`ItemSpec`]; what editing can change is owned here.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub index: usize,
    pub title: String,
    /// One value per field of the spec, in the same order.
    pub values: Vec<String>,
    pub notes: String,
    pub favourite: bool,
    pub modified: String,
    pub changed: String,
    /// Days since the password changed.
    pub age: u32,
}

impl Item {
    pub fn all() -> Vec<Self> {
        ITEMS
            .iter()
            .enumerate()
            .map(|(index, spec)| Self {
                index,
                title: spec.title.to_owned(),
                values: spec.fields.iter().map(|f| f.value.to_owned()).collect(),
                notes: spec.notes.to_owned(),
                favourite: spec.favourite,
                modified: spec.modified.to_owned(),
                changed: spec.changed.to_owned(),
                age: spec.age,
            })
            .collect()
    }

    pub fn spec(&self) -> &'static ItemSpec {
        &ITEMS[self.index]
    }

    pub fn vault(&self) -> VaultId {
        self.spec().vault
    }

    pub fn category(&self) -> Category {
        self.spec().category
    }

    /// Where the item's first field of `kind` is.
    pub fn field(&self, kind: FieldKind) -> Option<usize> {
        self.spec().fields.iter().position(|f| f.kind == kind)
    }

    pub fn value(&self, kind: FieldKind) -> Option<&str> {
        self.field(kind).map(|i| self.values[i].as_str())
    }

    pub fn password(&self) -> Option<&str> {
        self.value(FieldKind::Password)
    }

    /// The line under the title in the list: who you sign in as, or what the item is.
    pub fn subtitle(&self) -> String {
        let spec = self.spec();
        match spec.category {
            Category::Card => {
                let number = self.values.get(1).map_or("", String::as_str);
                format!("•••• {}", &number[number.len().saturating_sub(4)..])
            }
            Category::Note => self.notes.split(['.', ',']).next().unwrap_or("").to_owned(),
            Category::SshKey => self
                .value(FieldKind::Mono)
                .and_then(|key| key.rsplit(' ').next())
                .unwrap_or("")
                .to_owned(),
            Category::Login | Category::Identity => self
                .spec()
                .fields
                .iter()
                .position(|f| f.kind == FieldKind::Text)
                .map_or_else(String::new, |i| self.values[i].clone()),
        }
    }

    /// The letter on the item's tile.
    pub fn letter(&self) -> String {
        self.title
            .chars()
            .find(|c| c.is_alphanumeric())
            .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect())
    }

    /// Whether a search for `query` (already lower case) finds the item.
    pub fn matches(&self, query: &str) -> bool {
        let spec = self.spec();
        query.is_empty()
            || self.title.to_lowercase().contains(query)
            || spec.tags.iter().any(|t| t.contains(query))
            || spec.fields.iter().zip(&self.values).any(|(field, value)| {
                matches!(field.kind, FieldKind::Text | FieldKind::Url)
                    && value.to_lowercase().contains(query)
            })
    }
}

/// The values an item is being edited into. Saving copies them back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub title: String,
    pub values: Vec<String>,
    pub notes: String,
}

impl Draft {
    pub fn of(item: &Item) -> Self {
        Self {
            title: item.title.clone(),
            values: item.values.clone(),
            notes: item.notes.clone(),
        }
    }
}
