//! Switches the main monitor between its normal and a stretched resolution.

use std::{mem, ptr};
use windows_sys::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplaySettingsExW, DEVMODEW, DISPLAY_DEVICEW,
};

const CURRENT: u32 = u32::MAX; // ENUM_CURRENT_SETTINGS
const SAVED: u32 = u32::MAX - 1; // ENUM_REGISTRY_SETTINGS
const CDS_UPDATEREGISTRY: u32 = 0x1;
const CDS_NORESET: u32 = 0x1000_0000;
const DM_POSITION: u32 = 0x20;
const DM_SIZE_RATE_SCALING: u32 = 0x8_0000 | 0x10_0000 | 0x40_0000 | 0x2000_0000;
const ATTACHED: u32 = 0x1;
const PRIMARY: u32 = 0x4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    pub w: u32,
    pub h: u32,
    pub hz: u32,
}

impl Mode {
    pub fn label(&self) -> String {
        format!("{}x{}", self.w, self.h)
    }
    fn same_size(&self, o: &Mode) -> bool {
        self.w == o.w && self.h == o.h
    }
    pub fn aspect(&self) -> f32 {
        self.w as f32 / self.h.max(1) as f32
    }
}

type DeviceName = [u16; 32];

/// Names of all connected monitors and whether each is the main one
fn devices() -> Vec<(DeviceName, bool)> {
    let mut list = Vec::new();
    for i in 0.. {
        let mut d: DISPLAY_DEVICEW = unsafe { mem::zeroed() };
        d.cb = mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(ptr::null(), i, &mut d, 0) } == 0 {
            break;
        }
        if d.StateFlags & ATTACHED != 0 {
            list.push((d.DeviceName, d.StateFlags & PRIMARY != 0));
        }
    }
    list
}

fn read(dev: &DeviceName, which: u32) -> Option<DEVMODEW> {
    let mut m: DEVMODEW = unsafe { mem::zeroed() };
    m.dmSize = mem::size_of::<DEVMODEW>() as u16;
    (unsafe { EnumDisplaySettingsExW(dev.as_ptr(), which, &mut m, 0) } != 0).then_some(m)
}

fn mode_of(m: &DEVMODEW) -> Mode {
    Mode { w: m.dmPelsWidth, h: m.dmPelsHeight, hz: m.dmDisplayFrequency }
}

pub struct Display {
    dev: DeviceName,
    native: Mode,
    /// What Windows uses while the game is closed
    pub normal: Mode,
    /// Stretched resolutions this monitor offers, sharpest first
    pub stretched: Vec<Mode>,
}

impl Display {
    pub fn detect() -> Option<Self> {
        let dev = devices().into_iter().find(|d| d.1)?.0;
        let all: Vec<Mode> = (0..).map_while(|i| read(&dev, i)).map(|m| mode_of(&m)).collect();
        let native = *all.iter().max_by_key(|m| (m.w as u64 * m.h as u64, m.hz))?;
        let saved = mode_of(&read(&dev, SAVED)?);
        // A stretched resolution may already be saved. Then the monitor's own resolution is the normal one.
        let normal = if (saved.aspect() - native.aspect()).abs() > 0.05 { native } else { saved };
        Some(Self { dev, native, normal, stretched: pick_stretched(&all, normal) })
    }

    pub fn current(&self) -> Option<Mode> {
        read(&self.dev, CURRENT).map(|m| mode_of(&m))
    }

    pub fn is_stretched(&self) -> bool {
        self.current().is_some_and(|c| self.stretched.iter().any(|s| s.same_size(&c)))
    }

    fn change(&self, to: Mode, from: u32, flags: u32) -> i32 {
        let Some(mut m) = read(&self.dev, from) else { return -1 };
        m.dmPelsWidth = to.w;
        m.dmPelsHeight = to.h;
        m.dmDisplayFrequency = to.hz;
        m.dmFields = DM_SIZE_RATE_SCALING;
        // 0 = default, 1 = stretch over the whole monitor. The native resolution only accepts the default.
        m.Anonymous1.Anonymous2.dmDisplayFixedOutput = if to.same_size(&self.native) { 0 } else { 1 };
        unsafe { ChangeDisplaySettingsExW(self.dev.as_ptr(), &m, ptr::null_mut(), flags, ptr::null()) }
    }

    /// Temporary and not saved: after a restart Windows always comes back in the normal resolution
    pub fn apply(&self, to: Mode) -> Result<(), i32> {
        if self.current().is_some_and(|c| c.same_size(&to)) {
            return Ok(());
        }
        match self.change(to, CURRENT, 0) {
            0 => Ok(()),
            code => Err(code),
        }
    }

    /// Back to the resolution Windows has saved, on all monitors
    pub fn restore(&self) -> Result<(), i32> {
        match unsafe { ChangeDisplaySettingsExW(ptr::null(), ptr::null(), ptr::null_mut(), 0, ptr::null()) } {
            0 => Ok(()),
            code => Err(code),
        }
    }

    /// Saves the normal resolution without switching now. Monitors to the right move along.
    pub fn save_normal(&self) {
        let Some(old) = read(&self.dev, SAVED).map(|m| mode_of(&m)) else { return };
        if old == self.normal || self.change(self.normal, SAVED, CDS_UPDATEREGISTRY | CDS_NORESET) != 0 {
            return;
        }
        for (dev, primary) in devices() {
            let Some(mut m) = read(&dev, SAVED) else { continue };
            let x = unsafe { m.Anonymous1.Anonymous2.dmPosition.x };
            if primary || x < old.w as i32 {
                continue;
            }
            m.Anonymous1.Anonymous2.dmPosition.x = x + self.normal.w as i32 - old.w as i32;
            m.dmFields = DM_POSITION;
            let flags = CDS_UPDATEREGISTRY | CDS_NORESET;
            unsafe { ChangeDisplaySettingsExW(dev.as_ptr(), &m, ptr::null_mut(), flags, ptr::null()) };
        }
    }
}

/// Full monitor height is sharpest, because only the width gets stretched
fn pick_stretched(all: &[Mode], normal: Mode) -> Vec<Mode> {
    let mut list: Vec<Mode> = all
        .iter()
        .copied()
        .filter(|m| m.hz == normal.hz && m.w >= 1280 && m.w < normal.w)
        .filter(|m| m.h == normal.h || (m.w, m.h) == (1680, 1050) || (m.w, m.h) == (1280, 960))
        .collect();
    list.sort_by_key(|m| (m.h != normal.h, std::cmp::Reverse(m.w)));
    list.dedup();
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_full_height_first() {
        let m = |w, h, hz| Mode { w, h, hz };
        let all = [m(1280, 960, 200), m(1440, 1080, 60), m(1440, 1080, 200), m(1440, 1080, 200), m(1680, 1050, 200), m(1920, 1080, 200), m(800, 600, 200)];
        let got = pick_stretched(&all, m(1920, 1080, 200));
        assert_eq!(got, [m(1440, 1080, 200), m(1680, 1050, 200), m(1280, 960, 200)]);
    }
}
