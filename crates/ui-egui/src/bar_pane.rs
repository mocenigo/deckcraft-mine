//! macOS: the title bar and the status bar are each drawn by a pane with its own context (`craft::window::panes`) at
//! the platform's scale, so the interface size (the window's zoom) leaves them the size they are on screen, as the
//! traffic lights are. The shell keeps the bar's room at that scale (`Slot::unzoomed`).

use craft::ui::runtime::windows::{WindowAction, WindowHost};
use craft::window::panes::{Pane, Place};
use craft::window::policy::Frame;
use egui::{Context, Pos2, Rect, Ui};

use crate::SlideApp;
use crate::state::Brightness;
use crate::theme::{self, Tokens};

/// A bar's pane, with what was last given to its context.
pub struct BarPane {
    pane: Pane,
    language: Option<String>,
    brightness: Option<Brightness>,
    shown: bool,
}

/// Which bar: its index in [`SlideApp::bar_panes`], its name and its place in the window's Tab order.
#[derive(Clone, Copy)]
pub enum Bar {
    Title = 0,
    Status = 1,
}

/// Draws `contents` as `bar` in the slot's room `ui` covers. On macOS a pane draws the bar at the platform's scale,
/// in the room the slot keeps for it; elsewhere the bar is drawn in the slot itself and zooms with the interface.
pub fn show(app: &mut SlideApp, ui: &mut Ui, bar: Bar, mut contents: impl FnMut(&mut SlideApp, &mut Ui, Option<Frame>)) {
    if !app.integrated_titlebar {
        contents(app, ui, None);
        return;
    }
    let chrome = Tokens::get(ui.ctx()).chrome;
    let window = ui.ctx().clone();
    let frame = WindowHost::of(&window).frame();
    let zoom = window.zoom_factor();
    // The slot keeps the bar's room at the platform's scale: the pane draws in it one point to one point.
    let rect = ui.max_rect();
    let (name, place) = match bar {
        Bar::Title => ("Title bar", Place::Before),
        Bar::Status => ("Status bar", Place::After),
    };
    let mut pane = app.bar_panes[bar as usize].take().unwrap_or_else(|| BarPane::new(app, &window, name, place));
    pane.pane.set_label(name);
    let ctx = pane.pane.context();
    let language = app.host.language_code();
    if pane.language.as_deref() != Some(language) {
        crate::app::ui_fonts().ui_language(language).install(ctx);
        pane.language = Some(language.to_owned());
    }
    if pane.brightness != Some(app.ui.brightness) {
        theme::apply(ctx, &tokens(app.ui.brightness));
        pane.brightness = Some(app.ui.brightness);
    }
    // The pane's points to the window's: the interface size over the strip the slot keeps.
    let strip = Rect::from_min_size(Pos2::ZERO, rect.size() * zoom);
    pane.pane.show(&window, 1.0, rect.min, strip, |ui| {
        // A pane's context has no window record, so the title bar's own move band stands for no OS window inside it.
        // The bar registers one itself, under the buttons, and asks the window it belongs to to start the move on the
        // press: the pane stops taking pointer events once the pointer leaves its strip, and a drag leaves it at once.
        let id = egui::Id::new(("deckcraft.bar move band", bar as u8, ui.ctx().viewport_id()));
        let title = matches!(bar, Bar::Title);
        let band = title.then(|| ui.interact(strip, id, egui::Sense::click_and_drag()));
        ui.painter().rect_filled(strip, 0.0, chrome);
        ui.scope_builder(egui::UiBuilder::new().max_rect(strip), |ui| contents(app, ui, Some(frame.clone())));
        // The status bar's band lies over the bar, which senses its own background; it takes drags only, and a
        // press egui gives a control (a button's click) stays with the control.
        let band = band.unwrap_or_else(|| ui.interact(strip, id, egui::Sense::DRAG));
        // A press on a control (a button, the zoom slider) stays with it: any widget under the pointer that senses
        // clicks or drags, other than the band and the bar's own background, which spans the whole strip.
        let on_control = || {
            let Some(pos) = ui.input(|i| i.pointer.interact_pos()) else { return false };
            ui.ctx().viewport(|v| {
                v.prev_pass.widgets.get_layer(ui.layer_id()).any(|w| {
                    w.id != band.id
                        && (w.sense.senses_click() || w.sense.senses_drag())
                        && w.interact_rect.width() < strip.width() * 0.9
                        && w.interact_rect.contains(pos)
                })
            })
        };
        if band.is_pointer_button_down_on() && ui.input(|i| i.pointer.any_pressed()) && (title || !on_control()) {
            WindowHost::of(&window).act(window.viewport_id(), WindowAction::StartMove);
        } else if title && band.double_clicked() {
            WindowHost::of(&window).act(window.viewport_id(), WindowAction::ToggleMaximize);
        }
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

/// The chrome's tokens in `brightness` (the preferences' own brightness, not the theme's).
fn tokens(brightness: Brightness) -> Tokens {
    match brightness {
        Brightness::Light => Tokens::light(),
        Brightness::Dark => Tokens::dark(),
    }
}

impl BarPane {
    fn new(app: &SlideApp, window: &Context, name: &str, place: Place) -> Self {
        let pane = Pane::new(window, name, place);
        // The bar's controls are craft components: their clicks and drags need the runtime on the pane's context too.
        let spec = craft::ui::runtime::InstallSpec::new(WindowHost::of(window).shell(), std::sync::Arc::new(craft::window::system::NoWindows));
        let fonts = crate::app::ui_fonts().ui_language(app.host.language_code());
        if craft::ui::shell::embed::install(pane.context(), spec, &fonts).is_err() {
            fonts.install(pane.context());
        }
        theme::apply(pane.context(), &tokens(app.ui.brightness));
        Self { pane, language: Some(app.host.language_code().to_owned()), brightness: Some(app.ui.brightness), shown: false }
    }
}
