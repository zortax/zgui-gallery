//! The one language registry every code block shares.

#[cfg(not(target_arch = "wasm32"))]
use zgui_editor::LanguageConfig;
use zgui_editor::LanguageRegistry;

thread_local! {
    static REGISTRY: LanguageRegistry = {
        let registry = LanguageRegistry::new().with_bundled();
        // The CSS grammar does not compile for a browser build yet.
        #[cfg(not(target_arch = "wasm32"))]
        registry.register(LanguageConfig {
            name: "css".to_owned(),
            language: tree_sitter_css::LANGUAGE.into(),
            highlight_query: tree_sitter_css::HIGHLIGHTS_QUERY.to_owned(),
            injections_query: None,
            extensions: vec!["css".to_owned()],
        });
        registry
    };
}

/// The bundled zgui-editor languages, with CSS added.
///
/// The registry is a cheap handle onto shared tables, so every editor in the gallery uses the
/// same one.
#[must_use]
pub fn languages() -> LanguageRegistry {
    REGISTRY.with(LanguageRegistry::clone)
}

#[cfg(test)]
mod tests {
    use super::languages;

    #[test]
    fn every_code_block_language_is_registered() {
        let registry = languages();
        for name in [
            "rust", "css", "toml", "bash", "json", "markdown", "python", "yaml",
        ] {
            assert!(registry.by_name(name).is_some(), "{name} is missing");
        }
    }

    #[test]
    fn css_highlights() {
        let config = languages().by_name("css").unwrap();
        let spans = zgui_editor::highlight(&config, ".a { color: red; }").unwrap();
        assert!(!spans.lines[0].is_empty());
    }
}
