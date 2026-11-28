// SPDX-License-Identifier: GPL-3.0-or-later
//! `data/locales/<tag>/` — locale catalogs (item 8, M0.5; RULE-ERR-002/003, RULE-DATA-003).
//! Each locale is a DIRECTORY (M3-15, RULE-DATA-005): `index.toml` carries `[meta]` and
//! every other `*.toml` part carries a `[messages]` table (quoted dotted keys); the loader
//! merges the parts at compile time. English (`en`) is the reference locale and the
//! fallback: every key must exist in every shipped locale (parity is enforced here and by
//! `xtask govern errors`/`govern ui`), and every `i18n_key` in `data/errors.toml` must have
//! a message in every locale. `govern data` fails if a part file on disk is not listed in
//! the locale's `PARTS` (the SSOT of part files).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::PrimaryDataError;

/// The part files of the `en` catalog, in load order (`index.toml` first — it has [meta]).
pub const EN_PARTS: &[&str] = &[
    "index.toml",
    "app.toml",
    "errors.toml",
    "gallery-app.toml",
    "gallery-atoms.toml",
    "gallery-atoms02.toml",
    "gallery-atoms03.toml",
    "gallery-atoms04.toml",
    "gallery-charts.toml",
    "gallery-common.toml",
    "gallery-components.toml",
    "gallery-layer.toml",
    "gallery-m01.toml",
    "gallery-m02.toml",
    "gallery-m03.toml",
    "gallery-molecules.toml",
    "gallery-o01.toml",
    "gallery-o02.toml",
    "gallery-organisms.toml",
    "gallery-ours.toml",
    "gallery-search.toml",
    "gallery-section.toml",
    "gallery-system.toml",
    "gallery-templates.toml",
    "gallery-tokens.toml",
    "gallery-viz.toml",
];
/// The part files of the `ro` catalog (same names as `en` — parity is governed).
pub const RO_PARTS: &[&str] = EN_PARTS;

const EN_RAW_PARTS: &[(&str, &str)] = &[
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/index.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/index.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/app.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/app.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/errors.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/errors.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-app.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-app.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms02.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms02.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms03.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms03.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms04.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-atoms04.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-charts.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-charts.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-common.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-common.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-components.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-components.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-layer.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-layer.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-m01.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-m01.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-m02.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-m02.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-m03.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-m03.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-molecules.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-molecules.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-o01.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-o01.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-o02.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-o02.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-organisms.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-organisms.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-ours.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-ours.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-search.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-search.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-section.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-section.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-system.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-system.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-templates.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-templates.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-tokens.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-tokens.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-viz.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/en/gallery-viz.toml"
        )),
    ),
];
const RO_RAW_PARTS: &[(&str, &str)] = &[
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/index.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/index.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/app.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/app.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/errors.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/errors.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-app.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-app.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms02.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms02.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms03.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms03.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms04.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-atoms04.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-charts.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-charts.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-common.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-common.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-components.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-components.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-layer.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-layer.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-m01.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-m01.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-m02.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-m02.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-m03.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-m03.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-molecules.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-molecules.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-o01.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-o01.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-o02.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-o02.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-organisms.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-organisms.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-ours.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-ours.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-search.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-search.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-section.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-section.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-system.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-system.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-templates.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-templates.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-tokens.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-tokens.toml"
        )),
    ),
    (
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-viz.toml"
        ),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/locales/ro/gallery-viz.toml"
        )),
    ),
];

/// Locale file metadata.
#[derive(Debug, Clone, Deserialize)]
pub struct LocaleMeta {
    /// ISO 639-1 tag, must equal the file stem (`en`, `ro`).
    pub locale: String,
    /// Human-readable language name.
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct LocaleFile {
    meta: LocaleMeta,
    messages: HashMap<String, String>,
}

/// A shipped locale with parsed messages.
#[derive(Debug)]
pub struct Locale {
    /// ISO 639-1 tag.
    pub tag: &'static str,
    /// Human-readable language name.
    pub name: &'static str,
    /// Flat message map (dotted keys).
    pub messages: &'static HashMap<String, String>,
}

/// Parse one locale directory (its `index.toml` meta + every `[messages]` part), merging
/// the parts into one flat map. Part order comes from the `PARTS` const (SSOT).
fn parse_locale(parts: &[(&str, &str)], expect_tag: &str) -> Result<LocaleFile, PrimaryDataError> {
    let mut meta: Option<LocaleMeta> = None;
    let mut messages: HashMap<String, String> = HashMap::new();
    for (name, raw) in parts {
        let table: toml::Table = toml::from_str(raw).map_err(|e| {
            PrimaryDataError::Invalid(format!(
                "locale part {expect_tag}/{name} failed to parse: {e}"
            ))
        })?;
        if let Some(m) = table.get("meta") {
            let parsed: LocaleMeta = m.clone().try_into().map_err(|e| {
                PrimaryDataError::Invalid(format!(
                    "locale part {expect_tag}/{name} has bad [meta]: {e}"
                ))
            })?;
            meta = Some(parsed);
        }
        if let Some(msgs) = table.get("messages").and_then(|v| v.as_table()) {
            for (k, v) in msgs {
                match v.as_str() {
                    Some(st) => {
                        if messages.insert(k.clone(), st.to_string()).is_some() {
                            return Err(PrimaryDataError::Invalid(format!(
                                "locale {expect_tag}: duplicate key {k:?} across parts"
                            )));
                        }
                    }
                    None => {
                        return Err(PrimaryDataError::Invalid(format!(
                            "locale part {expect_tag}/{name}: key {k:?} is not a string"
                        )));
                    }
                }
            }
        }
    }
    let meta = meta.ok_or_else(|| {
        PrimaryDataError::Invalid(format!("locale {expect_tag} has no index.toml [meta]"))
    })?;
    if meta.locale != expect_tag {
        return Err(PrimaryDataError::Invalid(format!(
            "locale {expect_tag}/index.toml declares locale {:?}",
            meta.locale
        )));
    }
    if messages.is_empty() {
        return Err(PrimaryDataError::Invalid(format!(
            "locale {expect_tag} has no messages"
        )));
    }
    Ok(LocaleFile { meta, messages })
}

fn en_file() -> &'static LocaleFile {
    static FILE: OnceLock<LocaleFile> = OnceLock::new();
    FILE.get_or_init(|| parse_locale(EN_RAW_PARTS, "en").unwrap_or_else(|e| panic!("{e}")))
}

fn ro_file() -> &'static LocaleFile {
    static FILE: OnceLock<LocaleFile> = OnceLock::new();
    FILE.get_or_init(|| parse_locale(RO_RAW_PARTS, "ro").unwrap_or_else(|e| panic!("{e}")))
}

/// All shipped locales (reference locale first).
pub fn all() -> &'static [Locale] {
    static LOCALES: OnceLock<Vec<Locale>> = OnceLock::new();
    LOCALES.get_or_init(|| {
        vec![
            Locale {
                tag: "en",
                name: &en_file().meta.name,
                messages: &en_file().messages,
            },
            Locale {
                tag: "ro",
                name: &ro_file().meta.name,
                messages: &ro_file().messages,
            },
        ]
    })
}

/// Reference locale tag (`en`).
pub const REFERENCE: &str = "en";

/// Messages of a locale by tag, if shipped.
pub fn messages(tag: &str) -> Option<&'static HashMap<String, String>> {
    all().iter().find(|l| l.tag == tag).map(|l| l.messages)
}

/// Structural validation: files parse, meta tags match file stems, key parity across locales.
pub fn validate_structure() -> Result<(), PrimaryDataError> {
    // force parse (panics are converted to validation errors via validate entry below)
    let en = parse_locale(EN_RAW_PARTS, "en")?;
    let ro = parse_locale(RO_RAW_PARTS, "ro")?;
    let en_keys: std::collections::HashSet<_> = en.messages.keys().collect();
    let ro_keys: std::collections::HashSet<_> = ro.messages.keys().collect();
    let missing_in_ro: Vec<_> = en_keys.difference(&ro_keys).collect();
    let missing_in_en: Vec<_> = ro_keys.difference(&en_keys).collect();
    if !missing_in_ro.is_empty() || !missing_in_en.is_empty() {
        return Err(PrimaryDataError::Invalid(format!(
            "locale key parity violated; missing in ro: {missing_in_ro:?}; missing in en: {missing_in_en:?}"
        )));
    }
    Ok(())
}

/// Every `i18n_key` in the error registry must have a message in every shipped locale.
pub fn validate_covers_errors(errors: &[crate::errors::ErrorDef]) -> Result<(), PrimaryDataError> {
    for e in errors {
        for locale in all() {
            if !locale.messages.contains_key(&e.i18n_key) {
                return Err(PrimaryDataError::Invalid(format!(
                    "error {} i18n_key {:?} has no message in locale {}",
                    e.code, e.i18n_key, locale.tag
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_parse_and_have_parity() {
        validate_structure().unwrap();
    }

    /// M3-15 guard: every part file parses on its own and carries exactly one of
    /// [meta] / [messages]; the merged catalogs keep exact key parity.
    #[test]
    fn locale_parts_parse_and_merge_cleanly() {
        for (parts, tag) in [(EN_RAW_PARTS, "en"), (RO_RAW_PARTS, "ro")] {
            for (name, raw) in parts {
                let table: toml::Table = raw
                    .parse()
                    .unwrap_or_else(|e| panic!("{tag}/{name} does not parse: {e}"));
                let has_meta = table.contains_key("meta");
                let has_messages = table.contains_key("messages");
                assert!(
                    has_meta ^ has_messages,
                    "{tag}/{name} must carry exactly one of [meta] / [messages]"
                );
            }
        }
        assert_eq!(EN_PARTS.len(), RO_PARTS.len());
        let en = en_file();
        let ro = ro_file();
        assert_eq!(en.messages.len(), ro.messages.len());
        for k in en.messages.keys() {
            assert!(ro.messages.contains_key(k), "key {k:?} missing in ro");
        }
    }

    #[test]
    fn reference_locale_is_en() {
        assert_eq!(REFERENCE, "en");
        assert!(messages("en").is_some());
        assert!(messages("ro").is_some());
        assert!(messages("fr").is_none());
    }
}
