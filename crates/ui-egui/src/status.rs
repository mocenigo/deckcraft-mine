//! Slide position, proofing language, view commands and zoom in the shared status bar.

use craft::behavior::{IconId, ZoomScheme, kurbo::Size};
use craft::theme::variant::Tone;
use craft::ui::bars::{Bar, BarKind, StatusMessage};
use craft::ui::buttons::{IconButton, Link, LinkLook, ToggleButton};
use craft::ui::choice::Segmented;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::{Divider, Shade, Text};
use craft::ui::runtime::commands::CommandRef;
use craft::ui::runtime::env::{Env, with_env};
use craft::ui::text::ZoomField;
use craft::ui::value_drag::{Slider, SliderScale};
use egui::Ui;
use serde_json::json;

use crate::icons::Icon;
use crate::{SlideApp, ViewMode};

craft::ui::words! {
    /// Status readouts and the names of the view and zoom controls.
    struct StatusWords {
        status_bar: plain = "Status Bar";
        slide_count: template "status.slideCount" = "Slide {slide} of {count}";
        slide_master: plain = "Slide Master";
        language_unchecked: template "status.languageUnchecked" = "{language} (not checked)";
        language: plain = "Language";
        notes: plain = "Notes";
        comments: plain = "Comments";
        views: plain = "Presentation Views";
        normal: plain = "Normal";
        sorter: plain = "Slide Sorter";
        reading: plain = "Reading View";
        slide_show: plain = "Slide Show";
        zoom_out: plain = "Zoom Out";
        zoom: plain = "Zoom";
        zoom_in: plain = "Zoom In";
        zoom_level: plain = "Zoom level";
        fit: plain = "Fit slide to current window";
    }
}

/// Shows slide position, language and transient status beside the view and zoom controls.
pub fn status_bar(app: &mut SlideApp, ui: &mut Ui) {
    crate::bar_pane::show(app, ui, crate::bar_pane::Bar::Status, status_bar_contents);
}

/// The status bar's contents, drawn in the room the bar's slot keeps.
fn status_bar_contents(app: &mut SlideApp, ui: &mut Ui, frame: Option<craft::window::policy::Frame>) {
    let in_pane = frame.is_some();
    let env = Env::of(ui);
    let words = env.words::<StatusWords>();
    let Some(st) = app.session.active() else { return };
    let count = st.doc.slides.len();
    let counter = if st.selection.target == deckcraft_engine::Target::Slides {
        words
            .slide_count
            .fill(&[
                ("slide", &env.format().integer((st.selection.slide + 1).min(count.max(1)) as u64)),
                ("count", &env.format().integer(count as u64)),
            ])
            .into()
    } else {
        words.slide_master.clone()
    };
    let document = Size::new(st.doc.slide_size.width, st.doc.slide_size.height);
    let (lang, no_proof) = crate::dialogs::selected_language(app);
    let language = crate::squiggles::display_lang_name(ui.ctx(), &lang);
    let language = if no_proof { words.language_unchecked.fill(&[("language", &language)]) } else { language };
    let message = app.shown_status();
    // Only a transient message needs waking to expire; the standing notice stays.
    let expiring = app.fresh_status().is_some();
    let mut open_language = false;
    Bar::new(words.status_bar.clone(), BarKind::Status)
        .trailing(|ui, _| {
            let env = Env::of(ui);
            controls(app, ui, &env, &words, document, in_pane);
        })
        .show(ui, |ui, _| {
            Text::new(counter.clone()).shade(Shade::Muted).show(ui);
            let link = with_env(
                ui,
                |scope| {
                    scope.values.set(LinkLook::Plain);
                },
                |ui| Link::new(language.clone()).shade(Shade::Muted).tooltip(words.language.clone()).show(ui),
            );
            open_language |= link.clicked();
            if let Some(message) = &message {
                StatusMessage::new(tl!(message).to_owned()).tone(Tone::Accent).show(ui);
                if expiring {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                }
            }
        });
    if open_language {
        app.open_dialog("language", json!({}));
    }
}

fn controls(app: &mut SlideApp, ui: &mut Ui, env: &Env, words: &StatusWords, document: Size, in_pane: bool) {
    // A bar drawn in a pane (macOS) has a context of its own, with no command board: a command button there would
    // fire into nothing, so its buttons run their commands on the app themselves.
    let command = |app: &mut SlideApp, ui: &mut Ui, icon: IconId, id: &str, label: &craft::ui::runtime::env::Label| {
        if in_pane {
            let out = IconButton::new(icon).label(label.clone()).show(ui);
            if out.clicks > 0 {
                let _ = app.run(id, json!({}));
            }
        } else {
            IconButton::command(icon, CommandRef::new(id)).label(label.clone()).show(ui);
        }
    };
    if in_pane {
        let comments = app.ui.pane.as_deref() == Some("comments");
        if ToggleButton::new(words.notes.clone(), Bind::given(app.ui.notes)).icon(Icon::NotesSmall.id()).show(ui).clicks > 0 {
            let _ = app.run("view.notes", json!({"on": !app.ui.notes}));
        }
        if ToggleButton::new(words.comments.clone(), Bind::given(comments)).icon(Icon::CommentsSmall.id()).show(ui).clicks > 0 {
            let _ = app.run("view.pane", json!({"pane": "comments", "toggle": true}));
        }
    } else {
        // PLAN: plan error: ribbon-w3 must publish checked view.notes and view.pane {pane: comments, toggle: true} states
        ToggleButton::command("view.notes").label(words.notes.clone()).icon(Icon::NotesSmall.id()).show(ui);
        ToggleButton::command(CommandRef::with_params("view.pane", json!({"pane": "comments", "toggle": true})))
            .label(words.comments.clone())
            .icon(Icon::CommentsSmall.id())
            .show(ui);
    }
    Divider::vertical().show(ui);
    let entries = [
        Entry::new(ViewMode::Normal, words.normal.clone()).icon(Icon::ViewNormalSmall.id()),
        Entry::new(ViewMode::Sorter, words.sorter.clone()).icon(Icon::ViewSorterSmall.id()),
        Entry::new(ViewMode::Reading, words.reading.clone()).icon(Icon::ViewReadingSmall.id()),
    ];
    let views = Segmented::new(words.views.clone(), Bind::given(app.ui.view), &entries).show(ui);
    if let Some(view) = views.value() {
        let command = match view {
            ViewMode::Normal => Some("view.normal"),
            ViewMode::Sorter => Some("view.sorter"),
            ViewMode::Reading => Some("view.reading"),
            _ => None,
        };
        if let Some(command) = command {
            let _ = app.run(command, json!({}));
        }
    }
    command(app, ui, Icon::ViewShowSmall.id(), "show.fromCurrent", &words.slide_show);
    Divider::vertical().show(ui);
    command(app, ui, Icon::ZoomOut.id(), "view.zoomOut", &words.zoom_out);
    let scheme = env.view().get::<ZoomScheme>();
    let pixels = f64::from(env.scale.0);
    // PLAN: assumed SlideApp::canvas_scale(&self) -> f32 (canvas-w6)
    let device = f64::from(app.canvas_scale()) * pixels;
    let percent = scheme.percent(device);
    let range = scheme.percent(scheme.min(document).min(device))..=scheme.percent(scheme.max_device().max(device));
    let slider = Slider::new(Bind::given(percent), range)
        .scale(SliderScale::Log)
        .label(words.zoom.clone())
        .value_text(env.units().zoom_percent(percent))
        .show(ui);
    if let Some(percent) = slider.events.landed() {
        let device = scheme.clamp(scheme.device(*percent), document);
        app.ui.zoom = Some((device / pixels) as f32);
    }
    command(app, ui, Icon::ZoomIn.id(), "view.zoomIn", &words.zoom_in);
    let field = ZoomField::new(words.zoom_level.clone(), Some(app.canvas_view), document).show(ui);
    if let Some(view) = field.view.landed() {
        app.canvas_view = *view;
        app.ui.zoom = Some(view.zoom as f32);
    }
    if let Some(invalid) = field.invalid_zoom {
        app.set_status(invalid.message(env));
    }
    command(app, ui, Icon::FitSmall.id(), "view.fit", &words.fit);
}
