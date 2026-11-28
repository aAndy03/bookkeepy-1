// SPDX-License-Identifier: GPL-3.0-or-later
//! Motion (`data/theme/motion.toml`).

use super::*;

const MOTION_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/motion.toml"
));

/// Parsed `motion.toml`.
#[derive(Debug, Deserialize)]
struct MotionFile {
    #[serde(default)]
    duration: BTreeMap<String, u32>,
    #[serde(default)]
    easing: BTreeMap<String, EasingRaw>,
    #[serde(default)]
    delay: BTreeMap<String, u32>,
    #[serde(default)]
    skeleton: SkeletonRaw,
}

#[derive(Debug, Default, Deserialize)]
struct SkeletonRaw {
    #[serde(rename = "cycle-ms", default)]
    cycle_ms: u32,
}

#[derive(Debug, Deserialize)]
struct EasingRaw {
    bezier: [f32; 4],
}

/// Motion tokens: durations/easings/delays (ms) + the skeleton cycle.
#[derive(Debug, Clone)]
pub struct Motion {
    /// Durations, ms (`instant` … `camera`, `snap`).
    pub duration: BTreeMap<String, u32>,
    /// Easings as cubic-bezier `[x1, y1, x2, y2]` (`standard` … `camera`).
    pub easing: BTreeMap<String, [f32; 4]>,
    /// Delays, ms (`spinner`, `loading-min`, `tooltip`).
    pub delay: BTreeMap<String, u32>,
    /// One skeleton highlight sweep, ms.
    pub skeleton_cycle_ms: u32,
}

/// Motion tokens (`data/theme/motion.toml`).
pub fn motion() -> &'static Motion {
    static TOKENS: OnceLock<Motion> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let file: MotionFile = toml::from_str(MOTION_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/motion.toml failed to parse: {e}"));
        Motion {
            duration: file.duration,
            easing: file
                .easing
                .into_iter()
                .map(|(k, v)| (k, v.bezier))
                .collect(),
            delay: file.delay,
            skeleton_cycle_ms: file.skeleton.cycle_ms,
        }
    })
}
