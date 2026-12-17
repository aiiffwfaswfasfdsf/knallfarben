//! Full-screen color filter through the Windows Magnification API, the same technique Windows uses
//! for its own color filters. Nothing is loaded into the game.

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Magnification::{
    MagInitialize, MagSetFullscreenColorEffect, MagUninitialize, MAGCOLOREFFECT,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub saturation: f32,
    pub contrast: f32,
    pub brightness: f32,
    pub blue_sky: f32,
    pub less_red: f32,
}

impl Look {
    const fn new(saturation: f32, contrast: f32, brightness: f32, blue_sky: f32, less_red: f32) -> Self {
        Self { saturation, contrast, brightness, blue_sky, less_red }
    }
}

pub const NORMAL: Look = Look::new(1.0, 1.0, 0.0, 0.0, 0.0);
pub const PUNCHY: Look = Look::new(1.8, 1.08, 0.02, 0.04, 0.0);
pub const PRESETS: [(&str, Look); 4] = [
    ("Normal", NORMAL),
    ("Vivid", Look::new(1.4, 1.04, 0.01, 0.02, 0.0)),
    ("Punchy", PUNCHY),
    ("Extreme", Look::new(2.4, 1.15, 0.03, 0.06, 0.35)),
];

impl Default for Look {
    fn default() -> Self {
        PUNCHY
    }
}

/// 5x5 matrix for a row vector [r g b a 1]
pub fn matrix(l: &Look) -> [f32; 25] {
    const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];
    let gain = [1.0 - l.blue_sky * 0.5, 1.0, 1.0 + l.blue_sky];
    let mut m = [0.0; 25];
    for i in 0..3 {
        for j in 0..3 {
            let own = if i == j { l.saturation } else { 0.0 };
            m[i * 5 + j] = (LUMA[i] * (1.0 - l.saturation) + own) * l.contrast * gain[j];
        }
    }
    // Less red: replace part of the red with green before the colors are boosted. Grays stay gray.
    for j in 0..3 {
        let red = m[j];
        m[j] = red * (1.0 - l.less_red);
        m[5 + j] += red * l.less_red;
        m[20 + j] = (1.0 - l.contrast) / 2.0 + l.brightness;
    }
    m[18] = 1.0;
    m[24] = 1.0;
    m
}

/// Must be created and used on the same thread. Dropping it brings the normal colors back.
pub struct Filter {
    ready: bool,
    applied: Option<Look>,
}

impl Filter {
    pub fn new() -> Self {
        Self { ready: unsafe { MagInitialize() } != 0, applied: None }
    }

    /// Returns false when Windows refuses the filter. The next call tries again.
    pub fn set(&mut self, look: Look) -> bool {
        if self.applied != Some(look) {
            let effect = MAGCOLOREFFECT { transform: matrix(&look) };
            let ok = self.ready && unsafe { MagSetFullscreenColorEffect(&effect) } != 0;
            self.applied = ok.then_some(look);
        }
        self.applied.is_some()
    }

    /// Windows may drop the filter when the resolution changes
    pub fn invalidate(&mut self) {
        self.applied = None;
    }
}

impl Drop for Filter {
    fn drop(&mut self) {
        self.invalidate();
        self.set(NORMAL);
        if self.ready {
            unsafe { MagUninitialize() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(l: &Look, rgb: [f32; 3]) -> [f32; 3] {
        let m = matrix(l);
        std::array::from_fn(|j| (0..3).map(|i| rgb[i] * m[i * 5 + j]).sum::<f32>() + m[20 + j])
    }

    #[test]
    fn normal_changes_nothing() {
        for (a, b) in apply(&NORMAL, [0.2, 0.5, 0.8]).into_iter().zip([0.2, 0.5, 0.8]) {
            assert!((a - b).abs() < 1e-5);
        }
    }

    #[test]
    fn gray_stays_gray_without_blue_sky() {
        let l = Look { blue_sky: 0.0, less_red: 0.5, ..PUNCHY };
        let [r, g, b] = apply(&l, [0.5; 3]);
        assert!((r - g).abs() < 1e-5 && (g - b).abs() < 1e-5);
    }

    #[test]
    fn less_red_calms_skin_tones() {
        let skin = [0.75, 0.55, 0.43];
        let extreme = PRESETS[3].1;
        let full = apply(&Look { less_red: 0.0, ..extreme }, skin);
        assert!(apply(&extreme, skin)[0] < full[0] - 0.1);
    }
}
