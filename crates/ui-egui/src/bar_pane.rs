//! macOS: the title bar and the status bar are each drawn by a pane with its own context (`craft_window::panes`) at
//! the platform's scale, so the interface size (the window's zoom) leaves them the size they are on screen, as the
//! traffic lights are. Each window has its own panes, in its own viewport.

use craft_window::panes::{Pane, Place};
use egui::{Context, Rect, Ui};

use crate::SlideApp;
use crate::theme::{self, Brightness, Tokens};

/// A bar's pane, with what was last given to its context.
pub struct BarPane {
    pane: Pane,
    /// The viewport the pane was made in: a window moved into the root viewport makes its panes again.
    viewport: egui::ViewportId,
    faces: Option<usize>,
    brightness: Option<Brightness>,
    shown: bool,
}

/// Which bar: its index in `SlideApp::bar_panes`, its name and its place in the window's Tab order.
#[derive(Clone, Copy)]
pub enum Bar {
    Title = 0,
    Status = 1,
}

/// Lays out `panel` as a bar `height` points tall on screen and draws `contents` in it, with a `Ui` over the bar's
/// rect. On macOS the window's panel only keeps the bar's room and a pane draws the bar at the platform's scale.
pub fn show(app: &mut SlideApp, ui: &mut Ui, panel: egui::Panel, height: f32, bar: Bar, mut contents: impl FnMut(&mut SlideApp, &mut Ui)) {
    let chrome = Tokens::get(ui.ctx()).chrome;
    let panel = panel.frame(egui::Frame::NONE.fill(chrome));
    if !app.integrated_titlebar {
        panel.exact_size(height).show(ui, |ui| contents(app, ui));
        return;
    }
    let window = ui.ctx().clone();
    let rect = panel.exact_size(height / window.zoom_factor()).show(ui, |_| {}).response.rect;
    let (name, place) = match bar {
        Bar::Title => ("Title bar", Place::Before),
        Bar::Status => ("Status bar", Place::After),
    };
    let mut pane =
        app.bar_panes[bar as usize].take().filter(|p| p.viewport == window.viewport_id()).unwrap_or_else(|| BarPane::new(&window, name, place));
    pane.pane.set_label(name);
    let ctx = pane.pane.context();
    if pane.faces != Some(app.ui_fonts.faces.len()) {
        theme::install_fonts_with(ctx, &app.ui_fonts.faces);
        pane.faces = Some(app.ui_fonts.faces.len());
    }
    if pane.brightness != Some(app.ui.brightness) {
        theme::apply(ctx, &Tokens::for_brightness(app.ui.brightness));
        pane.brightness = Some(app.ui.brightness);
    }
    let origin = egui::pos2(rect.left(), window.viewport_rect().top());
    // Window points → pane points.
    let to_pane = window.pixels_per_point() / window.native_pixels_per_point().unwrap_or(1.0);
    let strip = Rect::from_min_max(egui::Pos2::ZERO + (rect.min - origin) * to_pane, egui::Pos2::ZERO + (rect.max - origin) * to_pane);
    pane.pane.show(&window, 1.0, origin, strip, |ui| {
        ui.painter().rect_filled(strip, 0.0, chrome);
        ui.scope_builder(egui::UiBuilder::new().max_rect(strip), |ui| contents(app, ui));
    });
    pane.shown = true;
    app.bar_panes[bar as usize] = Some(pane);
}

/// A bar not drawn this pass (in the slide show, Backstage) has its pane run empty, so it takes no pointer.
pub fn hide_unshown(app: &mut SlideApp, window: &Context) {
    for pane in app.bar_panes.iter_mut().flatten() {
        if !std::mem::take(&mut pane.shown) {
            pane.pane.show(window, 1.0, window.viewport_rect().min, Rect::NOTHING, |_| {});
        }
    }
}

impl BarPane {
    fn new(window: &Context, name: &str, place: Place) -> Self {
        Self { pane: Pane::new(window, name, place), viewport: window.viewport_id(), faces: None, brightness: None, shown: false }
    }
}
