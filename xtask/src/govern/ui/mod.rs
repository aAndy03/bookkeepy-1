// SPDX-License-Identifier: GPL-3.0-or-later

//! govern ui — the gallery + ui crate gate, split per check (M3-14 800-line guard).

mod i18n;
mod inventory;
mod meta;
mod registry;
mod traits;
mod util;

pub(super) use inventory::{ui_input_placeholders, ui_inventory_sections};

pub(super) use i18n::ui_i18n_keys;

pub(super) use meta::ui_widget_meta;

pub(super) use registry::ui_widget_registry;

pub(super) use traits::ui_trait_manager;

pub(super) use util::{registered_trait_ids, widget_dirs};

// SPDX-License-Identifier: GPL-3.0-or-later
pub(super) fn ui() -> bool {
    let inventory = ui_inventory_sections();
    let placeholders = ui_input_placeholders();
    let i18n = ui_i18n_keys();
    let meta = ui_widget_meta();
    let traits = ui_trait_manager();
    let registry = ui_widget_registry();
    if inventory.0 && placeholders.0 && i18n.0 && meta.0 && traits.0 && registry.0 {
        println!(
            "govern ui: PASS ({} gpui-kit components: {} covered, {} exceptions; {} widget meta(s), {} registry entries, {} trait id(s) managed; {} inline i18n key use(s); text inputs carry placeholders)",
            inventory.1, inventory.2, inventory.3, meta.1, registry.1, traits.1, i18n.1
        );
        true
    } else {
        eprintln!("govern ui: FAIL");
        false
    }
}
