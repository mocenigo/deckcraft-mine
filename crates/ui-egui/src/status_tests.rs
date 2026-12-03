//! The status bar's free part moves the window where the OS draws the frame, as the title bar does.

use craft::window::policy::Frame;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use crate::{Services, Session, SlideApp};

/// The production window under `frame`, with the presentation open.
fn harness(frame: Frame) -> Harness<'static, SlideApp> {
    crate::test_harness::harness_with(
        Session::with_new(),
        Services::default(),
        Harness::builder().with_size(egui::vec2(1200.0, 800.0)).with_step_dt(1.0 / 60.0),
        |platform| platform.frame = frame,
    )
}

/// Whether a press-and-drag from the node labelled `on` in the status bar moves the window.
fn drag_moves(frame: Frame, on: &str) -> bool {
    let mut h = harness(frame);
    h.run_steps(3);
    let status_y = h.get_by_role_and_label(egui::accesskit::Role::Button, "Fit slide to current window").rect().center().y;
    let from = h.get_all_by_label(on).find(|n| n.rect().y_range().contains(status_y)).expect("in the status bar").rect().center();
    let mut started = false;
    let mut step = |h: &mut Harness<'_, SlideApp>| {
        h.step();
        started |= h.output().viewport_output.values().any(|v| v.commands.iter().any(|c| matches!(c, egui::ViewportCommand::StartDrag)));
    };
    h.hover_at(from);
    step(&mut h);
    h.drag_at(from);
    step(&mut h);
    for i in 1..=4 {
        h.hover_at(from + egui::vec2(0.0, -10.0 * i as f32));
        step(&mut h);
    }
    h.drop_at(from + egui::vec2(0.0, -40.0));
    step(&mut h);
    started
}

/// On macOS a drag on the status bar's plain text moves the window, as the title bar does; a drag that starts on one of
/// its controls leaves it where it is, and so does a frame the system draws.
#[test]
fn dragging_the_empty_status_bar_moves_the_window_on_macos() {
    let mac = Frame::Inset(Default::default());
    assert!(drag_moves(mac.clone(), "Slide 1 of 1"), "a drag on the slide counter moves the window");
    assert!(!drag_moves(mac, "Zoom In"), "a drag from the Zoom In button leaves the window where it is");
    assert!(!drag_moves(Frame::Native, "Slide 1 of 1"), "under the system's title bar the status bar does not move the window");
}
