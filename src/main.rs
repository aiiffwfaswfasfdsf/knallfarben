//! Knallfarben: color filter, crosshair and automatic stretched resolution for ROB RUN.
//! Loads nothing into the game and changes no game files. Closing the window resets everything.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod color;
mod display;
mod engine;
mod game;
mod overlay;
mod shapes;

use eframe::egui::{self, Align, Color32, Layout, RichText, TextureHandle, TextureOptions};
use engine::{Settings, Shared};
use shapes::{Cross, SHAPES};
use std::{ops::RangeInclusive, path::PathBuf, ptr};
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION};

const APP: &str = "Knallfarben for ROB RUN";
const ICON: [usize; 2] = [40, 36];
const PREVIEW: [usize; 2] = [340, 120];
const SWATCHES: [(&str, [u8; 3]); 8] = [
    ("Green", [0, 255, 0]),
    ("Cyan", [0, 255, 255]),
    ("Yellow", [255, 255, 0]),
    ("Pink", [255, 0, 255]),
    ("Red", [255, 32, 32]),
    ("Orange", [255, 153, 0]),
    ("Blue", [60, 130, 255]),
    ("White", [255, 255, 255]),
];

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Colors,
    Crosshair,
    Stretched,
}

struct App {
    shared: Shared,
    settings: Settings,
    modes: Vec<String>,
    tab: Tab,
    minimize: bool,
    preview: Option<(Cross, TextureHandle)>,
    icons: Option<([u8; 3], Vec<TextureHandle>)>,
}

fn texture(ctx: &egui::Context, name: &str, cross: &Cross, size: [usize; 2]) -> TextureHandle {
    let img = egui::ColorImage::from_rgba_premultiplied(size, &shapes::render(cross, size[0], size[1], 1.0));
    ctx.load_texture(name, img, TextureOptions::LINEAR)
}

fn slider(ui: &mut egui::Ui, label: &str, v: &mut f32, range: RangeInclusive<f32>, step: f64, show: fn(f32) -> String) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(show(*v)));
    });
    ui.spacing_mut().slider_width = ui.available_width();
    ui.add(egui::Slider::new(v, range).step_by(step).show_value(false));
    ui.add_space(4.0);
}

fn percent(v: f32) -> String {
    format!("{:.0} %", v * 100.0)
}
fn whole(v: f32) -> String {
    format!("{v:.0}")
}
fn hundredths(v: f32) -> String {
    format!("{:.0}", v * 100.0)
}

impl App {
    fn colors(&mut self, ui: &mut egui::Ui, status: &str) {
        let s = &mut self.settings;
        ui.label(RichText::new(status).size(15.0).strong());
        ui.add_space(10.0);
        ui.columns(color::PRESETS.len(), |cols| {
            for (ui, (name, look)) in cols.iter_mut().zip(color::PRESETS) {
                let button = egui::Button::new(name).selected(s.look == look).min_size(egui::vec2(ui.available_width(), 34.0));
                if ui.add(button).clicked() {
                    s.look = look;
                }
            }
        });
        ui.add_space(14.0);
        let l = &mut s.look;
        slider(ui, "Saturation", &mut l.saturation, 1.0..=3.0, 0.05, percent);
        slider(ui, "Contrast", &mut l.contrast, 0.8..=1.4, 0.01, percent);
        slider(ui, "Brightness", &mut l.brightness, -0.1..=0.2, 0.01, hundredths);
        slider(ui, "Blue sky", &mut l.blue_sky, 0.0..=0.25, 0.01, hundredths);
        slider(ui, "Less red", &mut l.less_red, 0.0..=0.6, 0.05, percent);
        ui.checkbox(&mut s.colors_on, "Filter on");
        ui.checkbox(&mut s.colors_everywhere, "Show colors outside ROB RUN too");
    }

    fn crosshair(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let c = &mut self.settings.cross;

        if self.preview.as_ref().map(|p| &p.0) != Some(c) {
            self.preview = Some((c.clone(), texture(&ctx, "preview", c, PREVIEW)));
        }
        if self.icons.as_ref().map(|i| i.0) != Some(c.color) {
            let small = |name: &str| Cross { shape: name.into(), color: c.color, size: 8.0, gap: 3.0, thick: 2.0, outline: 1.0, opacity: 1.0 };
            self.icons = Some((c.color, SHAPES.iter().map(|s| texture(&ctx, s.name, &small(s.name), ICON)).collect()));
        }

        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), PREVIEW[1] as f32), egui::Sense::hover());
        let (sky, ground) = rect.split_top_bottom_at_fraction(0.5);
        ui.painter().rect_filled(sky, 0.0, Color32::from_rgb(140, 195, 221));
        ui.painter().rect_filled(ground, 0.0, Color32::from_rgb(98, 125, 65));
        if let Some((_, tex)) = &self.preview {
            let area = egui::Rect::from_center_size(rect.center(), tex.size_vec2());
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(tex.id(), area, uv, Color32::WHITE);
        }
        ui.add_space(10.0);

        if let Some((_, icons)) = &self.icons {
            egui::Grid::new("shapes").spacing([5.0, 5.0]).show(ui, |ui| {
                for (i, (shape, tex)) in SHAPES.iter().zip(icons).enumerate() {
                    let image = egui::load::SizedTexture::new(tex.id(), tex.size_vec2());
                    let button = egui::ImageButton::new(image).selected(c.shape == shape.name);
                    if ui.add(button).on_hover_text(shape.name).clicked() {
                        c.shape = shape.name.into();
                    }
                    if i % 7 == 6 {
                        ui.end_row();
                    }
                }
            });
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (name, rgb) in SWATCHES {
                let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                if ui.add(egui::Button::new("").fill(fill).min_size(egui::vec2(26.0, 26.0))).on_hover_text(name).clicked() {
                    c.color = rgb;
                }
            }
            ui.color_edit_button_srgb(&mut c.color).on_hover_text("Any color");
        });
        ui.add_space(8.0);
        slider(ui, "Size", &mut c.size, 2.0..=60.0, 1.0, whole);
        slider(ui, "Thickness", &mut c.thick, 1.0..=14.0, 1.0, whole);
        slider(ui, "Gap", &mut c.gap, 0.0..=40.0, 1.0, whole);
        slider(ui, "Black outline", &mut c.outline, 0.0..=5.0, 1.0, whole);
        slider(ui, "Opacity", &mut c.opacity, 0.2..=1.0, 0.05, percent);
        ui.checkbox(&mut self.settings.cross_on, "Show crosshair in ROB RUN");
        ui.checkbox(&mut self.settings.cross_everywhere, "Show crosshair outside ROB RUN too");
    }

    fn stretched(&mut self, ui: &mut egui::Ui, status: &str) {
        let s = &mut self.settings;
        ui.label(RichText::new(status).size(15.0).strong());
        ui.add_space(6.0);
        ui.checkbox(&mut s.stretch_on, "Stretched while ROB RUN is running");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for m in &self.modes {
                ui.radio_value(&mut s.stretch_mode, m.clone(), m);
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("The resolution that uses the full height of your monitor looks sharpest. Stretched does not widen the crosshair.").size(12.0).weak());
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if std::mem::take(&mut self.minimize) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        let (color_status, stretch_status) = {
            let s = self.shared.lock();
            (s.color_status.clone(), s.stretch_status.clone())
        };
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(3, |cols| {
                for (ui, (tab, name)) in
                    cols.iter_mut().zip([(Tab::Colors, "Colors"), (Tab::Crosshair, "Crosshair"), (Tab::Stretched, "Stretched")])
                {
                    ui.vertical_centered_justified(|ui| ui.selectable_value(&mut self.tab, tab, RichText::new(name).strong()));
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                match self.tab {
                    Tab::Colors => self.colors(ui, &color_status),
                    Tab::Crosshair => self.crosshair(ui),
                    Tab::Stretched => self.stretched(ui, &stretch_status),
                }
                ui.add_space(12.0);
                ui.label(RichText::new("Keep this window open or minimized while you play. Closing it resets everything.").size(12.0).weak());
            });
        });
        let mut s = self.shared.lock();
        s.preview_colors = self.tab == Tab::Colors;
        if s.settings != self.settings {
            s.settings = self.settings.clone();
        }
    }
}

fn settings_file() -> PathBuf {
    let mut p = std::env::current_exe().unwrap_or_default();
    p.set_file_name("knallfarben-settings.json");
    p
}

fn message(text: &str) {
    let (text, title) = (game::wide(text), game::wide(APP));
    unsafe { MessageBoxW(ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONINFORMATION) };
}

fn main() {
    let launch = std::env::args().any(|a| a == "--launch");
    let name = game::wide("Local\\KnallfarbenRobRun");
    // Held until the program ends, so that only one copy changes colors and resolution
    let running = unsafe { CreateMutexW(ptr::null(), 1, name.as_ptr()).is_null() || GetLastError() == ERROR_ALREADY_EXISTS };
    if running {
        if launch {
            game::launch();
        } else {
            message("Knallfarben is already running. Check your taskbar.");
        }
        return;
    }
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let mut settings: Settings =
        std::fs::read_to_string(settings_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let display = display::Display::detect();
    let modes: Vec<String> = display.iter().flat_map(|d| d.stretched.iter().map(|m| m.label())).collect();
    if !modes.contains(&settings.stretch_mode) {
        settings.stretch_mode = modes.first().cloned().unwrap_or_default();
    }
    if let (true, Some(d)) = (settings.stretch_on, &display) {
        d.save_normal();
    }

    let shared = Shared::default();
    shared.lock().settings = settings.clone();
    let worker = {
        let shared = shared.clone();
        std::thread::spawn(move || engine::run(shared, display, launch))
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([390.0, 820.0]).with_min_inner_size([390.0, 360.0]),
        centered: true,
        ..Default::default()
    };
    let app_shared = shared.clone();
    let result = eframe::run_native(
        APP,
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            app_shared.lock().ctx = Some(cc.egui_ctx.clone());
            Ok(Box::new(App { shared: app_shared, settings, modes, tab: Tab::Colors, minimize: launch, preview: None, icons: None }))
        }),
    );

    // The worker puts colors and resolution back before the program ends
    let settings = {
        let mut s = shared.lock();
        s.stop = true;
        s.settings.clone()
    };
    let _ = worker.join();
    if let Ok(text) = serde_json::to_string_pretty(&settings) {
        let _ = std::fs::write(settings_file(), text);
    }
    if let Err(e) = result {
        message(&format!("The window could not be opened: {e}"));
    }
}
