//! Background thread that does the actual work, so everything also runs while the window is minimized.

use crate::color::{Filter, Look, NORMAL};
use crate::display::Display;
use crate::game::{self, Game};
use crate::overlay::Overlay;
use crate::shapes::Cross;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub look: Look,
    pub colors_on: bool,
    pub colors_everywhere: bool,
    pub cross: Cross,
    pub cross_on: bool,
    pub cross_everywhere: bool,
    pub stretch_on: bool,
    /// For example "1440x1080". Empty: take the sharpest one
    pub stretch_mode: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            look: Look::default(),
            colors_on: true,
            colors_everywhere: false,
            cross: Cross::default(),
            cross_on: true,
            cross_everywhere: false,
            stretch_on: true,
            stretch_mode: String::new(),
        }
    }
}

#[derive(Default)]
pub struct State {
    pub settings: Settings,
    /// Preview the colors while they are being adjusted in the window
    pub preview_colors: bool,
    pub color_status: String,
    pub stretch_status: String,
    pub ctx: Option<egui::Context>,
    pub stop: bool,
}

#[derive(Clone, Default)]
pub struct Shared(Arc<Mutex<State>>);

impl Shared {
    pub fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub fn run(shared: Shared, display: Option<Display>, launch: bool) {
    let mut filter = Filter::new();
    let mut overlay = Overlay::new();
    let mut game = Game::look();
    let mut game_on = game.running;
    let mut gone = 0;
    let mut seen = game_on;
    let mut failed: Option<(String, i32)> = None;
    let mut stretched = display.as_ref().is_some_and(Display::is_stretched);
    if launch {
        game::launch();
    }

    for tick in 0u32.. {
        overlay.pump();
        let (set, preview_colors, stop) = {
            let s = shared.lock();
            (s.settings.clone(), s.preview_colors, s.stop)
        };
        if stop {
            break;
        }

        if tick % 10 == 0 {
            game = Game::look();
            gone = if game.running { 0 } else { gone + 1 };
            game_on = game.running || (game_on && gone < 4);
            seen |= game_on;
        }

        // Resolution
        let mut stretch_status = "Stretched is off".to_string();
        if let Some(d) = &display {
            let mode = d.stretched.iter().find(|m| m.label() == set.stretch_mode).or(d.stretched.first());
            match mode {
                Some(m) if set.stretch_on && game_on => {
                    let label = m.label();
                    if failed.as_ref().is_some_and(|f| f.0 != label) {
                        failed = None;
                    }
                    if failed.is_none() && d.current().is_some_and(|c| c.label() != label) {
                        match d.apply(*m) {
                            Ok(()) => filter.invalidate(),
                            Err(code) => failed = Some((label.clone(), code)),
                        }
                    }
                    stretch_status = match &failed {
                        Some((_, code)) => format!("{label} was rejected (code {code})"),
                        None => {
                            stretched = true;
                            format!("Stretched is active: {label}")
                        }
                    };
                }
                _ => {
                    failed = None;
                    if stretched {
                        stretched = false;
                        let _ = d.restore();
                        filter.invalidate();
                    }
                    if mode.is_none() {
                        stretch_status = "This monitor offers no stretched resolution".into();
                    } else if set.stretch_on {
                        stretch_status = "Stretched is waiting for ROB RUN".into();
                    }
                }
            }
        }

        // Colors and crosshair
        let front = game::foreground_pid();
        let game_in_front = game.pids.contains(&front);
        let own_window = front == std::process::id();
        let colors = set.colors_on && (set.colors_everywhere || game_in_front || (own_window && preview_colors));
        let accepted = filter.set(if colors { set.look } else { NORMAL });
        let color_status = match (set.colors_on, accepted, colors) {
            (false, ..) => "Colors are off",
            (_, false, _) => "Windows is not accepting the filter right now",
            (_, _, true) => "Colors are active",
            _ => "Colors are waiting for ROB RUN",
        };
        if set.cross_on && (set.cross_everywhere || game_in_front) {
            overlay.show(&set.cross, display.as_ref().map_or(16.0 / 9.0, |d| d.normal.aspect()));
        } else {
            overlay.hide();
        }

        // Tell the window
        let finished = launch && seen && !game_on;
        let mut s = shared.lock();
        if s.color_status != color_status || s.stretch_status != stretch_status || finished {
            s.color_status = color_status.into();
            s.stretch_status = stretch_status;
            if let Some(ctx) = &s.ctx {
                if finished {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ctx.request_repaint();
            }
        }
        drop(s);
        std::thread::sleep(Duration::from_millis(50));
    }

    if let (true, Some(d)) = (stretched, &display) {
        let _ = d.restore();
    }
}
