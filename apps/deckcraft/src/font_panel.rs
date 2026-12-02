//! Font… (⌘T) opens the macOS font panel; each pick formats the selection through `format.fontDialog`.

use std::rc::Rc;

use craft::appkit::font_panel::{Face, FontPanel, Line, Pick};
use deckcraft_ui_egui::SlideApp;
use serde_json::{Map, Value, json};

/// Makes the panel and has Font… show it in place of the Font dialog.
pub fn install(app: &mut SlideApp, ctx: &egui::Context) -> Option<Rc<FontPanel>> {
    let ctx = ctx.clone();
    let panel = Rc::new(FontPanel::on_main_thread(move || ctx.request_repaint())?);
    let shown = panel.clone();
    app.services.show_fonts = Some(Box::new(move |family, size, bold, italic| shown.show(Face { family: family.into(), size, bold, italic })));
    Some(panel)
}

/// Applies the picks since the last pass, then keeps the open panel on the selection's font.
pub fn pass(panel: &FontPanel, app: &mut SlideApp) {
    for pick in panel.picks() {
        // An error shows in the status bar.
        let _ = app.run("format.fontDialog", params(&pick));
    }
    panel.follow(|| {
        let st = app.session.execute("format.state", &json!({})).unwrap_or_default();
        Face {
            family: st["font"].as_str().unwrap_or_default().into(),
            size: st["size"].as_f64().unwrap_or(18.0),
            bold: st["bold"].as_bool().unwrap_or(false),
            italic: st["italic"].as_bool().unwrap_or(false),
        }
    });
}

/// `format.fontDialog` parameters for what changed in the panel.
fn params(pick: &Pick) -> Value {
    let line = |l: Line| match l {
        Line::None => "none",
        Line::Single => "sng",
        Line::Double => "dbl",
    };
    let mut p = Map::new();
    if let Some(family) = &pick.family {
        p.insert("family".into(), json!(family));
    }
    if let Some(size) = pick.size {
        p.insert("size".into(), json!(size));
    }
    if let Some(bold) = pick.bold {
        p.insert("bold".into(), json!(bold));
    }
    if let Some(italic) = pick.italic {
        p.insert("italic".into(), json!(italic));
    }
    if let Some([r, g, b]) = pick.color {
        p.insert("color".into(), json!(format!("#{r:02X}{g:02X}{b:02X}")));
    }
    if let Some(u) = pick.underline {
        p.insert("underline".into(), json!(line(u)));
    }
    if let Some(s) = pick.strike {
        p.insert("strike".into(), json!(line(s)));
    }
    Value::Object(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_changed_becomes_a_parameter() {
        let pick = Pick { size: Some(24.0), color: Some([255, 0, 16]), underline: Some(Line::Double), ..Pick::default() };
        assert_eq!(params(&pick), json!({"size": 24.0, "color": "#FF0010", "underline": "dbl"}));
    }
}
