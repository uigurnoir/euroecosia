//! The font box: Word's plain font picker over the app's catalog and its one recent-fonts list.

use std::sync::{Arc, OnceLock};

use craft::font_manager::Catalog;
use craft::font_manager::picker::{FontPicker, FontPickerKind, FontPickerOutput, FontPickerSettings, MissingAdvice};
use craft::ui::contract::{Bind, Show as _};
use craft::ui::runtime::env::Label;
use egui::Ui;

use crate::WordApp;

/// A catalog a dialog form holds; forms compare equal when they hold the same catalog.
#[derive(Clone, Default)]
pub(crate) struct CatalogRef(pub Option<Arc<Catalog>>);

impl std::fmt::Debug for CatalogRef {
    /// The catalog itself is large and has no `Debug`: forms only need to say whether they hold one.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CatalogRef").field(&self.0.is_some()).finish()
    }
}

impl PartialEq for CatalogRef {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl CatalogRef {
    /// The catalog, when one is held.
    pub(crate) fn get(&self) -> Option<&Arc<Catalog>> {
        self.0.as_ref()
    }
}

/// No action rows after the font families: Euroecosia has one typography (Ryman Eco), so there is
/// nothing to add or load.
fn actions() -> Arc<Vec<Label>> {
    Arc::new(Vec::new())
}

/// One font box configuration: Word's plain list of recent fonts, the `actions` rows and all fonts,
/// with the note for a shown font that is not installed (`shown_as` names the face drawn instead).
pub fn font_picker<'a>(
    label: impl Into<Label>,
    family: Bind<'a, String>,
    catalog: &'a Arc<Catalog>,
    settings: Bind<'a, FontPickerSettings>,
    actions: &'a [Label],
    shown_as: Option<&'a str>,
) -> FontPicker<'a> {
    let picker = FontPicker::new(label, family, catalog).kind(FontPickerKind::Plain).settings(settings).actions(actions);
    let picker = if actions.is_empty() { picker } else { picker.advice(MissingAdvice::AddFont) };
    match shown_as {
        Some(face) => picker.shown_as(face),
        None => picker,
    }
}

/// The ribbon's and mini toolbar's font box over `family`. Add Font… and Load System Installed
/// Fonts… run their commands here; the output carries the pick and its hover preview.
pub fn font_box(ui: &mut Ui, app: &mut WordApp, label: impl Into<Label>, family: &mut String) -> FontPickerOutput {
    let warning = app.font_box_warning(family);
    let rows = actions();
    let catalog = app.font_catalog();
    // PLAN: assumed `UiState::font_picker: FontPickerSettings`, replacing `recent_fonts` (app-hub).
    font_picker(label, Bind::bound(family), &catalog, Bind::bound(&mut app.ui.font_picker), &rows, warning.as_deref()).show(ui)
}

impl WordApp {
    /// The font catalog every font box lists: the process's one catalog (or an isolated test
    /// catalog when set).
    pub(crate) fn font_catalog(&self) -> Arc<Catalog> {
        #[cfg(test)]
        if let Some(catalog) = &self.font_catalog {
            return Arc::clone(catalog);
        }
        single_font_catalog()
    }

    /// The font pickers' remembered state: stars and the one recent-fonts list.
    pub(crate) fn font_picker_settings(&self) -> FontPickerSettings {
        self.ui.font_picker.clone()
    }

    /// Stores the font pickers' remembered state a dialog's picker changed.
    pub(crate) fn set_font_picker_settings(&mut self, settings: FontPickerSettings) {
        self.ui.font_picker = settings;
    }
}

/// Euroecosia's one typography: a catalog holding only the bundled Ryman Eco, so every font box
/// lists one family and nothing else can be picked. No system, store or user fonts are scanned.
fn single_font_catalog() -> Arc<Catalog> {
    static ONLY: OnceLock<Arc<Catalog>> = OnceLock::new();
    Arc::clone(ONLY.get_or_init(|| {
        use craft::font_manager::craft_font_catalog::Os;
        use craft::font_manager::{FontEnv, Source};
        let env = FontEnv { os: Os::None, font_store: Some(std::path::PathBuf::from("__euroecosia_no_font_store__")), ..FontEnv::default() };
        let catalog = Arc::new(Catalog::new(env).with_font_service(false));
        if let Some((_, bytes)) = euroecosia_fonts::bundled_ryman().first() {
            let _ = catalog.add_static(bytes, Source::Bundled);
        }
        catalog
    }))
}
