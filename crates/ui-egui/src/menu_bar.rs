//! The native macOS menu bar: DeckCraft's menus ([`menu_tree`]), laid out by craft-menu. An item
//! runs its registry command, as a ribbon click does, and is dimmed or checked as the registry
//! states the command. A ⌘ shortcut reaches the window as the key press it is.

use craft::menu::{Chord, CommandRef, Document, Gate, ItemRole, ItemState, Layout, LayoutOptions, Menu, MenuBar, MenuRole, Node};
use craft::ui::contract::Tracked;
use craft::ui::runtime::commands::{FireSource, fire, resolve};
use serde_json::json;

use crate::SlideApp;

/// A feature DeckCraft doesn't have yet: shown, always dimmed.
const MISSING: &str = "app.missing";

/// One entry of the menu bar. `action` is a command id, optionally followed by a space and its JSON
/// params; `tool:<preset>` arms the shape tool, and "" is a feature DeckCraft doesn't have yet (shown
/// dimmed). `keys` is the shortcut DeckCraft already binds to the action, shown in the menu.
pub enum Entry {
    Item { label: &'static str, action: &'static str, keys: Option<&'static str> },
    Sub(&'static str, Vec<Entry>),
    Sep,
}

fn it(label: &'static str, action: &'static str) -> Entry {
    Entry::Item { label, action, keys: None }
}

fn key(label: &'static str, action: &'static str, keys: &'static str) -> Entry {
    Entry::Item { label, action, keys: Some(keys) }
}

fn sub(label: &'static str, entries: Vec<Entry>) -> Entry {
    Entry::Sub(label, entries)
}

/// The menu bar below the application menu: (menu, entries).
pub fn menu_tree() -> Vec<(&'static str, Vec<Entry>)> {
    use Entry::Sep;
    vec![
        (
            "File",
            vec![
                key("New Presentation", "file.new", "Cmd+N"),
                it("New from Template…", r#"app.backstage {"page":"new"}"#),
                key("Open…", "app.openDialog", "Cmd+O"),
                it("Open Recent", "app.backstage"),
                Sep,
                key("Close", "app.closePresentation", "Cmd+W"),
                key("Save", "file.save", "Cmd+S"),
                key("Save As…", "app.saveAsDialog", "Cmd+Shift+S"),
                it("Export…", "app.exportDialog"),
                Sep,
                it("Compress Pictures…", "picture.compress"),
                Sep,
                it("Page Setup…", r#"app.dialog {"id":"slideSize"}"#),
                key("Print…", "app.print", "Cmd+P"),
                Sep,
                it("Properties", r#"app.backstage {"page":"info"}"#),
            ],
        ),
        (
            "Edit",
            vec![
                key("Undo", "edit.undo", "Cmd+Z"),
                // macOS redoes with ⇧⌘Z; Windows and Linux with Ctrl+Y.
                key("Redo", "edit.redo", if cfg!(target_os = "macos") { "Cmd+Shift+Z" } else { "Cmd+Y" }),
                Sep,
                key("Cut", "edit.cut", "Cmd+X"),
                key("Copy", "edit.copy", "Cmd+C"),
                Sep,
                key("Paste", "edit.paste", "Cmd+V"),
                key("Paste Special…", "app.pasteSpecial", "Cmd+Alt+V"),
                key("Paste and Match Formatting", "edit.pasteText", "Cmd+Shift+V"),
                Sep,
                it("Clear", "edit.delete"),
                key("Select All", "edit.selectAll", "Cmd+A"),
                key("Duplicate", "edit.duplicate", "Cmd+D"),
                it("Delete Slide", "slide.delete"),
                Sep,
                sub(
                    "Find",
                    vec![
                        key("Find…", "app.find", "Cmd+F"),
                        key("Find and Replace…", "app.replace", "Cmd+Alt+F"),
                        it("Replace Fonts…", r#"app.dialog {"id":"replaceFonts"}"#),
                    ],
                ),
            ],
        ),
        (
            "View",
            vec![
                it("Normal", "view.normal"),
                it("Slide Sorter", "view.sorter"),
                it("Notes Page", "view.notesPage"),
                it("Outline View", "view.outline"),
                it("Reading View", "view.reading"),
                it("Presenter View", "show.presenter"),
                key("Slide Show", "show.fromStart", "Cmd+Shift+Enter"),
                Sep,
                sub(
                    "Master",
                    vec![it("Slide Master", "view.slideMaster"), it("Handout Master", "view.handoutMaster"), it("Notes Master", "view.notesMaster")],
                ),
                Sep,
                key("Ribbon", "view.collapseRibbon", "Cmd+F1"),
                Sep,
                it("Header and Footer…", r#"app.dialog {"id":"headerFooter"}"#),
                Sep,
                it("Ruler", "view.ruler"),
                sub(
                    "Grid and Guides",
                    vec![
                        key("Gridlines", "view.gridlines", "Shift+F9"),
                        key("Guides", "view.guides", "Alt+F9"),
                        Sep,
                        it("Grid Options…", "view.gridOptions"),
                    ],
                ),
                sub(
                    "Zoom",
                    vec![
                        it("Zoom…", "view.zoomDialog"),
                        key("Zoom In", "view.zoomIn", "Cmd+="),
                        key("Zoom Out", "view.zoomOut", "Cmd+-"),
                        key("Fit to Window", "view.fit", "Cmd+0"),
                    ],
                ),
            ],
        ),
        (
            "Insert",
            vec![
                key("New Slide", "slide.new", "Cmd+Shift+N"),
                it("Duplicate Slide", "slide.duplicate"),
                sub("Slides from", vec![it("Reuse Slides…", "app.reuseSlidesDialog"), it("Outline…", r#"app.dialog {"id":"outline"}"#)]),
                Sep,
                it("Section", "section.add"),
                it("Comment", r#"app.dialog {"id":"comment"}"#),
                Sep,
                it("Text Box", "insert.textBox"),
                it("Decorative Text", "insert.wordArt"),
                it("Header and Footer…", r#"app.dialog {"id":"headerFooter"}"#),
                it("Date and Time", "insert.dateTime"),
                it("Slide Number", "insert.slideNumber"),
                Sep,
                it("Table…", r#"app.dialog {"id":"table"}"#),
                sub(
                    "Chart",
                    vec![
                        it("Column", r#"insert.chart {"type":"Column"}"#),
                        it("Bar", r#"insert.chart {"type":"Bar"}"#),
                        it("Line", r#"insert.chart {"type":"Line"}"#),
                        it("Area", r#"insert.chart {"type":"Area"}"#),
                        it("Pie", r#"insert.chart {"type":"Pie"}"#),
                        it("Treemap", r#"insert.chart {"type":"Treemap"}"#),
                        it("Sunburst", r#"insert.chart {"type":"Sunburst"}"#),
                        it("Histogram", r#"insert.chart {"type":"Histogram"}"#),
                        it("Pareto", r#"insert.chart {"type":"Pareto"}"#),
                        it("Box and Whisker", r#"insert.chart {"type":"BoxWhisker"}"#),
                        it("X Y (Scatter)", r#"insert.chart {"type":"Scatter"}"#),
                        it("Waterfall", r#"insert.chart {"type":"Waterfall"}"#),
                        it("Funnel", r#"insert.chart {"type":"Funnel"}"#),
                        it("Stock", r#"insert.chart {"type":"Stock"}"#),
                        it("Surface", r#"insert.chart {"type":"Surface"}"#),
                        it("Radar", r#"insert.chart {"type":"Radar"}"#),
                        it("Filled Map", r#"insert.chart {"type":"RegionMap"}"#),
                    ],
                ),
                sub(
                    "Diagram",
                    vec![
                        it("List", r#"insert.smartArt {"kind":"list"}"#),
                        it("Process", r#"insert.smartArt {"kind":"process"}"#),
                        it("Cycle", r#"insert.smartArt {"kind":"cycle"}"#),
                        it("Hierarchy", r#"insert.smartArt {"kind":"hierarchy"}"#),
                        it("Matrix", r#"insert.smartArt {"kind":"matrix"}"#),
                        it("Pyramid", r#"insert.smartArt {"kind":"pyramid"}"#),
                        Sep,
                        it("More Diagrams…", r#"app.dialog {"id":"smartart"}"#),
                    ],
                ),
                Sep,
                sub(
                    "Picture",
                    vec![
                        it("Picture from File…", "app.insertPictureDialog"),
                        it("Photo Album…", "insert.photoAlbum"),
                        it("Edit Photo Album…", "insert.photoAlbumEdit"),
                    ],
                ),
                sub("Audio", vec![it("Audio from File…", "app.insertAudioDialog")]),
                sub("Video", vec![it("Video from File…", "app.insertVideoDialog")]),
                it("Equation", r#"app.dialog {"id":"equation"}"#),
                it("Symbol…", r#"app.dialog {"id":"symbol"}"#),
                sub(
                    "Shape",
                    vec![
                        it("Rectangle", "tool:rect"),
                        it("Rounded Rectangle", "tool:roundRect"),
                        it("Triangle", "tool:triangle"),
                        it("Oval", "tool:ellipse"),
                        it("Line", "tool:line"),
                    ],
                ),
                Sep,
                it("Icons…", "insert.icons"),
                Sep,
                sub(
                    "Zoom",
                    vec![
                        it("Summary Zoom", r#"insert.zoom {"kind":"summary"}"#),
                        it("Section Zoom", r#"insert.zoom {"kind":"section"}"#),
                        it("Slide Zoom", r#"insert.zoom {"kind":"slide"}"#),
                    ],
                ),
                Sep,
                sub(
                    "Action Buttons",
                    vec![
                        it("Back or Previous", r#"insert.actionButton {"kind":"back"}"#),
                        it("Forward or Next", r#"insert.actionButton {"kind":"forward"}"#),
                        it("Beginning", r#"insert.actionButton {"kind":"beginning"}"#),
                        it("End", r#"insert.actionButton {"kind":"end"}"#),
                        it("Home", r#"insert.actionButton {"kind":"home"}"#),
                        it("Information", r#"insert.actionButton {"kind":"information"}"#),
                        it("Return", r#"insert.actionButton {"kind":"return"}"#),
                        it("Video", r#"insert.actionButton {"kind":"movie"}"#),
                        it("Document", r#"insert.actionButton {"kind":"document"}"#),
                        it("Sound", r#"insert.actionButton {"kind":"sound"}"#),
                        it("Help", r#"insert.actionButton {"kind":"help"}"#),
                        it("Custom", r#"insert.actionButton {"kind":"custom"}"#),
                    ],
                ),
                it("Action Settings…", r#"app.dialog {"id":"action"}"#),
                Sep,
                key("Link…", r#"app.dialog {"id":"hyperlink"}"#, "Cmd+K"),
            ],
        ),
        (
            "Format",
            vec![
                key("Font…", "format.fontDialog", "Cmd+T"),
                it("Paragraph…", "format.paragraphDialog"),
                Sep,
                it("Bullets and Numbering…", r#"app.dialog {"id":"bullets"}"#),
                Sep,
                it("Columns…", "format.columns"),
                sub(
                    "Alignment",
                    vec![
                        key("Align Left", "format.alignLeft", "Cmd+L"),
                        key("Center", "format.alignCenter", "Cmd+E"),
                        key("Align Right", "format.alignRight", "Cmd+R"),
                        key("Justify", "format.justify", "Cmd+J"),
                    ],
                ),
                it("Size and Position…", "shape.sizePosition"),
                it("Right-to-Left Text Direction", "format.rtl"),
                Sep,
                key("Pick Up Object Style", "format.painter", "Cmd+Shift+C"),
                it("Animation Painter", "animation.painter"),
                Sep,
                it("Replace Fonts…", r#"app.dialog {"id":"replaceFonts"}"#),
                Sep,
                it("Theme Colors…", "design.colors"),
                it("Slide Background…", r#"view.pane {"pane":"background"}"#),
                Sep,
                it("Crop", "picture.crop"),
                Sep,
                it("Format Object…", r#"view.pane {"pane":"format"}"#),
            ],
        ),
        (
            "Arrange",
            vec![
                key("Bring to Front", "arrange.bringToFront", "Cmd+Shift+]"),
                key("Send to Back", "arrange.sendToBack", "Cmd+Shift+["),
                key("Bring Forward", "arrange.bringForward", "Cmd+]"),
                key("Send Backward", "arrange.sendBackward", "Cmd+["),
                Sep,
                key("Group", "arrange.group", "Cmd+Alt+G"),
                key("Ungroup", "arrange.ungroup", "Cmd+Alt+Shift+G"),
                key("Regroup", "arrange.regroup", "Cmd+Alt+J"),
                Sep,
                sub(
                    "Rotate or Flip",
                    vec![
                        it("Rotate Left 90°", "arrange.rotateLeft"),
                        it("Rotate Right 90°", "arrange.rotateRight"),
                        it("Flip Horizontal", "arrange.flipHorizontal"),
                        it("Flip Vertical", "arrange.flipVertical"),
                    ],
                ),
                sub(
                    "Align or Distribute",
                    vec![
                        it("Align Left", r#"arrange.align {"edge":"left"}"#),
                        it("Align Center", r#"arrange.align {"edge":"center"}"#),
                        it("Align Right", r#"arrange.align {"edge":"right"}"#),
                        it("Align Top", r#"arrange.align {"edge":"top"}"#),
                        it("Align Middle", r#"arrange.align {"edge":"middle"}"#),
                        it("Align Bottom", r#"arrange.align {"edge":"bottom"}"#),
                        Sep,
                        it("Distribute Horizontally", r#"arrange.distribute {"dir":"horizontal"}"#),
                        it("Distribute Vertically", r#"arrange.distribute {"dir":"vertical"}"#),
                    ],
                ),
                Sep,
                it("Selection Pane…", r#"view.pane {"pane":"selection"}"#),
            ],
        ),
        (
            "Tools",
            vec![
                key("Spelling…", r#"app.dialog {"id":"spelling"}"#, "F7"),
                key("Thesaurus…", "review.thesaurusPane", "Shift+F7"),
                it("Set Proofing Language…", r#"app.dialog {"id":"language"}"#),
                it("AutoCorrect Options…", r#"app.dialog {"id":"autocorrect"}"#),
                Sep,
                it("Check Accessibility", r#"app.dialog {"id":"accessibility"}"#),
                Sep,
                it("Add-ins…", ""),
            ],
        ),
        (
            "Slide Show",
            vec![
                key("Play from Start", "show.fromStart", "Cmd+Shift+Enter"),
                key("Play from Current Slide", "show.fromCurrent", "Cmd+Enter"),
                Sep,
                it("Custom Slide Show…", r#"app.dialog {"id":"customShow"}"#),
                Sep,
                it("Presenter View", "show.presenter"),
                Sep,
                it("Hide Slide", "slide.hide"),
                it("Set Up Show…", r#"app.dialog {"id":"setupShow"}"#),
            ],
        ),
        (
            "Window",
            vec![
                it("New Window", "view.newWindow"),
                key("Next Window", "window.next", "Cmd+`"),
                key("Previous Window", "window.previous", "Cmd+Shift+`"),
            ],
        ),
        (
            "Help",
            vec![
                it("About DeckCraft", "app.about"),
                key("Preferences…", "app.preferences", "Cmd+,"),
                it("Check for Updates…", "app.checkUpdates"),
                key("Command Palette", "app.palette", "Cmd+Shift+P"),
            ],
        ),
    ]
}

/// Which command's own state dims a dialog entry.
const GATES: &[(&str, &str)] = &[
    ("comment", "comment.add"),
    ("hyperlink", "insert.hyperlink"),
    ("action", "shape.action"),
    ("symbol", "insert.symbol"),
    ("equation", "insert.textBox"),
    ("table", "insert.table"),
    ("headerFooter", "design.headerFooter"),
    ("replaceFonts", "font.replace"),
    ("customShow", "show.customShow"),
    ("setupShow", "show.setup"),
    ("language", "format.language"),
    ("bullets", "format.bullets"),
    ("autocorrect", "text.autocorrect"),
    ("outline", "slide.fromOutline"),
    ("smartart", "insert.smartArt"),
    ("format", "shape.sizePosition"),
];

/// An entry's command: `id {json params}`, a shape tool, or [`MISSING`].
fn command(action: &str) -> CommandRef {
    if let Some(preset) = action.strip_prefix("tool:") {
        return crate::ribbon::states::tool_ref(&deckcraft_engine::ToolKind::Shape { preset: preset.into() }, false);
    }
    match action.split_once(' ') {
        Some((id, params)) => CommandRef::with_params(id, serde_json::from_str(params).unwrap_or_default()),
        None if action.is_empty() => CommandRef::new(MISSING),
        None => CommandRef::new(action),
    }
}

fn nodes(entries: Vec<Entry>) -> Vec<Node> {
    entries
        .into_iter()
        .map(|entry| match entry {
            Entry::Item { label, action, keys } => {
                let mut item = craft::menu::Item::new(command(action), label);
                if let Some(chord) = keys.and_then(|keys| Chord::parse(keys).ok()) {
                    item = item.shortcut(chord);
                }
                match action {
                    "app.about" => item.role(ItemRole::About).into(),
                    "app.preferences" => item.role(ItemRole::Settings).into(),
                    _ => item.into(),
                }
            }
            Entry::Sub(label, entries) => Node::submenu(label, nodes(entries)),
            Entry::Sep => Node::Separator,
        })
        .collect()
}

/// DeckCraft's menus with its open presentations, before the macOS layout.
pub fn menu_bar(app: &SlideApp) -> MenuBar {
    let roles =
        [("File", MenuRole::File), ("Edit", MenuRole::Edit), ("View", MenuRole::View), ("Window", MenuRole::Window), ("Help", MenuRole::Help)];
    let menus = menu_tree()
        .into_iter()
        .map(|(title, entries)| {
            let menu = Menu::new(title, nodes(entries));
            match roles.iter().find(|(name, _)| *name == title) {
                Some((_, role)) => menu.role(*role),
                None => menu,
            }
        })
        .collect();
    let active = app.session.active_index();
    let documents = app
        .session
        .documents()
        .iter()
        .enumerate()
        .map(|(index, doc)| Document::new(CommandRef::with_params("window.next", json!({"index": index})), doc.title()).active(active == Some(index)))
        .collect();
    MenuBar::new(menus).documents(documents)
}

/// The macOS layout of [`menu_bar`], each item enabled and checked as its command is now.
fn layout(app: &SlideApp, ctx: &egui::Context) -> Layout {
    let mut layout = craft::menu::mac_layout(&menu_bar(app), &LayoutOptions::new("DeckCraft"));
    let mut bar = Tracked::new(std::mem::take(&mut layout.bar));
    let backstage = app.backstage_open();
    craft::menu::apply_state(&mut bar, |command| {
        let gate = (command.id == "app.dialog")
            .then(|| command.params.get("id").and_then(|id| GATES.iter().find(|(dialog, _)| id == *dialog)))
            .flatten()
            .map_or_else(|| command.clone(), |(_, gate)| CommandRef::new(*gate));
        let resolved = resolve(ctx, gate.clone());
        // The File tab hides the presentation: nothing edits it from there, as with the keys.
        let edits = backstage && deckcraft_engine::find_command(&gate.id).is_some_and(|spec| spec.undoable);
        ItemState::default().enabled(resolved.enabled && !edits && command.id != MISSING).checked(resolved.checked)
    });
    layout.bar = bar.into_inner();
    layout
}

impl SlideApp {
    /// Install the native menu bar, once, from the eframe app creator. `false` when AppKit refused it.
    pub fn install_native_menu(&mut self, ctx: &egui::Context) -> bool {
        let bar = layout(self, ctx).bar;
        // The Window menu lists the presentations itself, in the one window.
        self.native_menu = craft::menu::mac::install_with(ctx, &bar, craft::menu::mac::MacOptions::default().window_list(false));
        if let Some(native) = self.native_menu.as_mut() {
            // With every window closed the hidden root runs no UI pass, where the clicks are taken: a click wakes it.
            let ctx = ctx.clone();
            native.on_command(Box::new(move |_| {
                craft::ui::shell::wake_root(&ctx);
                false
            }));
        }
        self.native_menu.is_some()
    }
}

/// The native menu's turn in a pass: its clicks fire as commands, then it takes this pass's states.
pub(crate) fn frame(app: &mut SlideApp, ctx: &egui::Context) {
    let Some(native) = app.native_menu.as_mut() else {
        return;
    };
    native.poll(ctx);
    native.set_gate(
        Gate::default()
            .modal(crate::dialogs::modal_open(ctx) || app.palette_open)
            .text_editing(craft::ui::runtime::windows::WindowHost::of(ctx).typing())
            // No window to take a key equivalent: it runs as a click.
            .no_window(app.doc_windows.as_ref().is_some_and(|windows| windows.no_window())),
    );
    for command in native.take_clicks(ctx) {
        fire(ctx, command, FireSource::Menu);
    }
    let layout = layout(app, ctx);
    let key = layout.bar.clone();
    if let Some(native) = app.native_menu.as_mut() {
        native.sync_with(&key, move || layout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(nodes: &[Node], out: &mut Vec<CommandRef>) {
        for node in nodes {
            match node {
                Node::Item(item) => out.push(item.command.clone()),
                Node::Submenu { children, .. } => items(children, out),
                _ => {}
            }
        }
    }

    /// Every entry runs a command DeckCraft has, and every shortcut reads as a chord.
    #[test]
    fn entries_run_known_commands_with_readable_shortcuts() {
        fn walk(entries: &[Entry]) {
            for entry in entries {
                match entry {
                    Entry::Item { action, keys, .. } => {
                        let id = command(action).id;
                        assert!(
                            id == MISSING
                                || deckcraft_engine::find_command(&id).is_some()
                                || crate::app::catalog::UI_COMMANDS.iter().any(|c| c.id == id),
                            "{action}"
                        );
                        if let Some(keys) = keys {
                            assert!(Chord::parse(keys).is_ok(), "{keys}");
                        }
                    }
                    Entry::Sub(_, entries) => walk(entries),
                    Entry::Sep => {}
                }
            }
        }
        for (_, entries) in menu_tree() {
            walk(&entries);
        }
    }

    /// About and Preferences go to the app menu, the presentations to the Window menu.
    #[test]
    fn mac_layout_places_about_preferences_and_presentations() {
        let h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
        let bar = craft::menu::mac_layout(&menu_bar(h.state()), &LayoutOptions::new("DeckCraft")).bar;
        let mut app_menu = Vec::new();
        items(&bar.menus[0].children, &mut app_menu);
        assert!(app_menu.contains(&CommandRef::new("app.about")) && app_menu.contains(&CommandRef::new("app.preferences")));
        let window = bar.menu(MenuRole::Window).expect("a Window menu");
        let mut listed = Vec::new();
        items(&window.children, &mut listed);
        assert!(listed.contains(&CommandRef::with_params("window.next", json!({"index": 0}))));
    }
}
