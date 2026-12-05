//! Preferences applies live and restores its opening settings through both Cancel paths.

use deckcraft_engine::Session;
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, Node};
use serde_json::{Value, json};

use craft::automation::control::{ControlRequest, Reply};

use crate::control::handle;
use crate::state::Brightness;
use crate::test_harness::harness;
use crate::{Services, SlideApp};

/// The slider itself, not the label drawn beside it.
fn interface_size<'a>(h: &'a Harness<'_, SlideApp>) -> Node<'a> {
    let mut sliders = h.query_all_by_role_and_label(egui::accesskit::Role::Slider, "Interface size");
    let slider = sliders.next().expect("the slider is there");
    assert!(sliders.next().is_none(), "exactly one Interface size slider");
    slider
}

fn open_options(h: &mut Harness<'_, SlideApp>) {
    h.state_mut().open_dialog("preferences", json!({}));
    h.run_steps(3);
}

fn dark(app: &SlideApp) -> bool {
    app.ui.brightness == Brightness::Dark
}

fn request(h: &mut Harness<'_, SlideApp>, method: &str, params: Value) {
    let (request, _reply) = ControlRequest::new(method, params);
    let ctx = h.ctx.clone();
    let Reply::Done(answer) = handle(h.state_mut(), &ctx, &request) else { panic!("{method} must reply") };
    assert_eq!(answer["ok"], true, "{method}: {answer}");
}

fn set(h: &mut Harness<'_, SlideApp>, field: &str, value: Value) {
    request(h, "ui.dialog.set", json!({ "dialog": "top", "field": field, "value": value }));
    h.run_steps(1);
}

/// Omitting any editing setting from the live writer or the opening snapshot loses either its preview or its rollback.
#[test]
fn options_cancel_undoes_every_editing_setting() {
    let mut h = harness(Session::with_new(), Services::default());
    let before = serde_json::to_value(&h.state().session.prefs).expect("preferences serialize");
    let mut edited = before.clone();
    for key in [
        "smartGuides",
        "snapToGrid",
        "smartQuotes",
        "autocorrect",
        "acTwoInitials",
        "acSentenceCaps",
        "acDays",
        "acCapsLock",
        "acFractions",
        "acOrdinals",
        "acLists",
    ] {
        edited[key] = json!(!before[key].as_bool().expect("a boolean preference"));
    }
    edited["author"] = json!(format!("{} Z", h.state().session.prefs.author));
    edited["units"] = json!(match h.state().session.prefs.units {
        deckcraft_geom::Unit::Centimeters => deckcraft_geom::Unit::Inches,
        _ => deckcraft_geom::Unit::Centimeters,
    });
    let changes: Vec<_> = edited.as_object().expect("preferences are an object").iter().filter(|(key, value)| before[*key] != **value).collect();

    for closing in ["ui.dialog.cancel", "ui.dialog.confirm"] {
        open_options(&mut h);
        for (key, value) in &changes {
            set(&mut h, key, (*value).clone());
            let applied = serde_json::to_value(&h.state().session.prefs).expect("preferences serialize");
            assert_eq!(&applied[*key], *value, "{key} applies before the dialog closes");
        }
        assert_eq!(serde_json::to_value(&h.state().session.prefs).unwrap(), edited, "all editing values applied");
        request(&mut h, closing, json!({ "dialog": "top" }));
        h.run_steps(1);
        let expected = if closing == "ui.dialog.cancel" { &before } else { &edited };
        assert_eq!(&serde_json::to_value(&h.state().session.prefs).unwrap(), expected, "{closing} settles the transaction");
        assert!(!super::open_keys(&h.ctx).iter().any(|key| key == "preferences"), "the dialog closes");
    }
}

/// A setting confirmed elsewhere while the modeless window is open is not part of this window's transaction.
#[test]
fn a_grid_spacing_confirmed_elsewhere_survives_cancel() {
    let mut h = harness(Session::with_new(), Services::default());
    open_options(&mut h);
    let guides = h.state().session.prefs.smart_guides;
    set(&mut h, "smartGuides", json!(!guides));
    let spacing = h.state().session.prefs.grid_spacing + 0.25;
    h.state_mut().session.prefs.grid_spacing = spacing;
    request(&mut h, "ui.dialog.cancel", json!({ "dialog": "top" }));
    h.run_steps(1);
    assert_eq!(h.state().session.prefs.smart_guides, guides, "Cancel undoes the window's own edit");
    assert_eq!(h.state().session.prefs.grid_spacing, spacing, "Cancel leaves the separately confirmed spacing alone");
}

/// `ui.dialog.close` on the current AutoCorrect form closes it alone: Preferences, and its Cancel, stay.
#[test]
fn closing_the_current_autocorrect_leaves_preferences_open() {
    let mut h = harness(Session::with_new(), Services::default());
    let dark_before = dark(h.state());
    open_options(&mut h);
    set(&mut h, "dark", json!(!dark_before));
    h.state_mut().open_dialog("autocorrect", json!({}));
    h.run_steps(3);
    request(&mut h, "ui.dialog.close", json!({ "dialog": "top" }));
    h.run_steps(1);
    assert!(super::open_keys(&h.ctx).iter().any(|key| key == "preferences"), "Preferences stays open with its transaction");
    request(&mut h, "ui.dialog.cancel", json!({ "dialog": "top" }));
    h.run_steps(1);
    assert_eq!(dark(h.state()), dark_before, "Cancel still undoes the edit made before AutoCorrect opened");
    assert!(!super::open_keys(&h.ctx).iter().any(|key| key == "preferences"), "the next close closes Preferences");
}

/// Appearance and scale belong to the same transaction even though they live outside engine preferences.
#[test]
fn options_cancel_puts_the_appearance_and_scale_back() {
    let mut h = harness(Session::with_new(), Services::default());
    h.ctx.on_end_pass(
        "preferences input across two passes",
        std::sync::Arc::new(|ui: &mut egui::Ui| {
            if ui.ctx().output(|output| output.num_completed_passes) == 0 {
                ui.ctx().request_discard("preferences input across two passes");
            }
        }),
    );
    let (dark_before, scale_before) = (dark(h.state()), h.state().ui.ui_scale);
    let scale_edited = if scale_before < 1.5 { scale_before + 0.25 } else { scale_before - 0.25 };
    let scale_committed = scale_edited - 0.1;

    for confirm in [false, true] {
        open_options(&mut h);
        let _ = interface_size(&h);
        set(&mut h, "dark", json!(!dark_before));
        assert_ne!(dark(h.state()), dark_before, "appearance applies with the dialog open");
        set(&mut h, "uiScale", json!(scale_edited));
        assert!((h.state().ui.ui_scale - scale_edited).abs() < f32::EPSILON, "scale applies with the dialog open");
        assert_ne!(h.state().ui.ui_scale, scale_before);
        // The slider shows percent.
        interface_size(&h).set_value_accesskit(f64::from(scale_committed) * 100.0);
        h.run_steps(1);
        assert!((h.state().ui.ui_scale - scale_committed).abs() < f32::EPSILON, "the slider's Set commits across a second pass");

        if confirm {
            request(&mut h, "ui.dialog.confirm", json!({ "dialog": "top" }));
        } else {
            h.key_press(egui::Key::Escape);
        }
        h.run_steps(2);
        let expected_dark = if confirm { !dark_before } else { dark_before };
        let expected_scale = if confirm { scale_committed } else { scale_before };
        assert_eq!(dark(h.state()), expected_dark, "the closing path settles appearance");
        assert!((h.state().ui.ui_scale - expected_scale).abs() < f32::EPSILON, "the closing path settles scale");
        assert!(!super::open_keys(&h.ctx).iter().any(|key| key == "preferences"), "the dialog closes");
    }
}

/// "Reset to 100%" next to Interface size goes back to 100% at once.
#[test]
fn interface_size_resets_to_100_percent() {
    let mut h = harness(Session::with_new(), Services::default());
    open_options(&mut h);
    set(&mut h, "uiScale", json!(1.5));
    assert!((h.state().ui.ui_scale - 1.5).abs() < f32::EPSILON);
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Reset to 100%").click_accesskit();
    h.run_steps(2);
    assert!((h.state().ui.ui_scale - 1.0).abs() < f32::EPSILON, "Reset sets 100%");
}

/// Replacement-list edits apply independently of the nested flags and the parent's cancelled settings.
#[test]
fn autocorrect_list_edits_survive_nested_and_preferences_cancel() {
    let mut h = harness(Session::with_new(), Services::default());
    let (from, to) = ("zzw17entry", "replacement");
    for remove in [false, true] {
        open_options(&mut h);
        h.state_mut().open_dialog("autocorrect", json!({}));
        h.run_steps(3);
        set(&mut h, "from", json!(from));
        set(&mut h, "to", json!(to));
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Add").click_accesskit();
        h.run_steps(2);
        assert!(h.state().session.prefs.ac_entries.iter().any(|(key, value)| key == from && value == to), "Add reaches the engine");
        if remove {
            set(&mut h, "from", json!(from));
            h.get_by_role_and_label(egui::accesskit::Role::Button, "Delete").click_accesskit();
            h.run_steps(2);
            assert!(!h.state().session.prefs.ac_entries.iter().any(|(key, _)| key == from), "Delete reaches the engine");
        }
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        request(&mut h, "ui.dialog.cancel", json!({ "dialog": "top" }));
        h.run_steps(2);
        assert_eq!(h.state().session.prefs.ac_entries.iter().any(|(key, _)| key == from), !remove, "neither Cancel undoes list edits");
    }
}

/// Preferences is the app's one window, not the drawn window's: ⌘, in a second presentation brings the same
/// transaction forward, and Cancel in it undoes the edit made from the first.
#[test]
fn preferences_is_one_window_for_the_app() {
    let mut h = harness(Session::with_new(), Services::default());
    h.state_mut().doc_windows = Some(crate::doc_windows::DocWindows::default());
    h.run();
    let dark_before = dark(h.state());
    open_options(&mut h);
    set(&mut h, "dark", json!(!dark_before));
    assert_ne!(dark(h.state()), dark_before, "the edit applies live");
    h.state_mut().run("file.new", json!({})).expect("a second presentation");
    h.run();
    h.state_mut().run("app.preferences", json!({})).expect("Preferences again");
    h.run_steps(2);
    assert_eq!(super::open_keys(&h.ctx).iter().filter(|key| *key == "preferences").count(), 1, "one window for the app");
    request(&mut h, "ui.dialog.cancel", json!({ "dialog": "top" }));
    h.run_steps(1);
    assert_eq!(dark(h.state()), dark_before, "Cancel undoes the edit made in the other window");
    assert!(!super::open_keys(&h.ctx).iter().any(|key| key == "preferences"), "the one window closes");
}
