//! Adaptive action placement in a protected workspace.

use egui::accesskit::Role;
use egui::os::OperatingSystem;
use egui::{
    Align, Event, Id, Key, Layout, Modifiers, MouseWheelSource, MouseWheelUnit, Shape, StrokeKind,
    TouchPhase, Ui,
};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::dialog::{self, Choice, FormAnchor, Outcome};
use flieder_egui::inputs::Edit;
use flieder_egui::{Action, Density, Motion, ViewTheme, protected_surface};

const COMMANDS: [&str; 3] = [
    "Keep every file that exists there",
    "Restore them all and rename the old",
    "Cancel",
];

#[derive(Default)]
struct State {
    open: bool,
    protected_error: Option<protected_surface::Error>,
    draft: String,
    chosen: Option<usize>,
}

fn draw(ui: &mut Ui, state: &mut State, form: bool, theme: ViewTheme, labels: [&str; 3]) {
    theme.apply(ui.style_mut());
    ui.add_space(80.0);
    let protected = protected_surface::show(
        ui,
        Id::unique("reserved"),
        48.0,
        Layout::left_to_right(Align::Center),
        |strip| {
            strip.button(
                Id::unique("pause"),
                egui::vec2(96.0, 48.0),
                "Pause",
                None,
                |_, _| {},
            )
        },
        |ui| {
            let opener = ui.add(Action::new(Id::unique("open"), "Open"));
            state.open |= opener.clicked();
            let [first, second, cancel] = labels;
            let choices = [
                Choice::new(0, first),
                Choice::new(1, second),
                Choice::cancel(2, cancel),
            ];
            let title = "Some files exist already";
            let result = if form {
                dialog::form_at(
                    ui,
                    FormAnchor::from(&opener),
                    state.open,
                    title,
                    &choices,
                    |ui| {
                        ui.label("The folder holds a file of the same name.");
                        let _event =
                            Edit::new(Id::unique("name"), "Name").show(ui, &mut state.draft, "");
                        true
                    },
                )
            } else {
                dialog::decide(ui, &opener, state.open, title, &choices)
            };
            match result {
                Outcome::Pending => (),
                Outcome::Chosen(key) => {
                    state.chosen = Some(key);
                    state.open = false;
                }
                Outcome::Dismissed => state.open = false,
            }
        },
    );
    state.protected_error = protected.err();
}

fn check_focus(host: &Harness<'_, State>, name: &str) {
    assert_eq!(
        host.state().protected_error,
        None,
        "complete reserved target"
    );
    let target = host.get_by_label(name);
    let bounds = target.rect();
    let dialog = host.get_by_role(Role::Dialog).rect();
    let stop = host.get_by_label("Pause").rect();
    assert!(target.is_focused(), "{name} focused");
    assert!(
        host.ctx.content_rect().expand(0.5).contains_rect(dialog) && dialog.top() >= stop.bottom(),
        "dialog {dialog:?} clear of {stop:?}"
    );
    assert!(
        dialog.expand(0.5).contains_rect(bounds),
        "{name} {bounds:?} within {dialog:?}"
    );
    assert!(host.output().shapes.iter().any(|entry|matches!(&entry.shape, Shape::Rect(frame)
       if frame.stroke_kind==StrokeKind::Outside && frame.rect.contains(bounds.center())
       && frame.stroke.width>=2.0 && entry.clip_rect.contains_rect(frame.rect.expand(frame.stroke.width)))),"{name} full ring in {dialog:?} at {bounds:?}");
}

fn cycle(form: bool, theme: ViewTheme, labels: [&str; 3]) {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(1.5)
        .build_ui_state(
            |ui, state| draw(ui, state, form, theme, labels),
            State::default(),
        );
    host.key_press(Key::Tab);
    host.run();
    host.get_by_label("Open").focus();
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().protected_error,
        None,
        "complete reserved target"
    );
    assert!(
        host.state().open && host.state().chosen.is_none(),
        "opening key"
    );
    if form {
        assert!(
            host.get_by_role(Role::TextInput).is_focused(),
            "first field"
        );
    } else {
        let [_, _, cancel] = labels;
        check_focus(&host, cancel);
    }
    for name in labels {
        host.key_press(Key::Tab);
        host.run();
        if host.get_by_label("Pause").is_focused() {
            host.key_press(Key::Tab);
            host.run();
        }
        check_focus(&host, name);
    }
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.state().chosen.is_none() && host.get_by_label("Open").is_focused(),
        "dismiss to opener"
    );
}

fn both_languages(form: bool) {
    let german = [
        "Vorhandene Dateien behalten",
        "Alte Versionen umbenennen und alle Dateien wiederherstellen",
        "Abbrechen",
    ];
    let mut system = Palette::brand(Mode::DarkContrast);
    system.control = system.canvas;
    system.accent = system.text;
    system.border = Rgb::new(204, 192, 226);
    let palettes = Mode::ALL.into_iter().map(Palette::brand).chain([system]);
    for palette in palettes {
        for motion in [Motion::Standard, Motion::Reduced] {
            for labels in [COMMANDS, german] {
                cycle(
                    form,
                    ViewTheme::new(palette, Density::Touch, motion),
                    labels,
                );
            }
        }
    }
}

#[test]
fn low_decision_reveals_each_action_below_the_reserved_strip() {
    both_languages(false);
}

#[test]
fn low_form_scrolls_its_actions_with_the_content() {
    both_languages(true);
}

#[test]
fn ordinary_forms_keep_the_host_order_and_a_fixed_footer() {
    for os in [
        OperatingSystem::Windows,
        OperatingSystem::Nix,
        OperatingSystem::Mac,
    ] {
        let mut host = Harness::builder()
            .with_os(os)
            .with_size(egui::vec2(480.0, 360.0))
            .build_ui_state(
                |ui, open: &mut bool| {
                    let palette = Palette::brand(Mode::Dark);
                    ViewTheme::new(palette, Density::Touch, Motion::Reduced).apply(ui.style_mut());
                    let opener = ui.add(Action::new(Id::unique("open"), "Open"));
                    let mut choices = [
                        Choice::primary(0, "Export", &palette),
                        Choice::new(1, "Preview"),
                        Choice::cancel(2, "Cancel"),
                    ];
                    if os != OperatingSystem::Windows {
                        choices.reverse();
                    }
                    let result = dialog::form_at(
                        ui,
                        FormAnchor::from(&opener),
                        *open,
                        "Files",
                        &choices,
                        |ui| {
                            for _ in 0..15 {
                                ui.label("A long list of attachments");
                            }
                            ui.add(Action::new(Id::unique("end"), "End"));
                            true
                        },
                    );
                    *open = result == Outcome::Pending;
                },
                true,
            );
        let export = host.get_by_label("Export").rect();
        let preview = host.get_by_label("Preview").rect();
        let cancel = host.get_by_label("Cancel").rect();
        assert_eq!(export.top(), cancel.top(), "one action row");
        assert_eq!(
            export.right() <= preview.left() && preview.right() <= cancel.left(),
            os == OperatingSystem::Windows,
            "host order on {os:?}"
        );
        host.get_by_label("End").focus();
        host.run();
        assert_eq!(
            export,
            host.get_by_label("Export").rect(),
            "fixed actions on {os:?}"
        );
    }
}

#[test]
fn scrolling_to_an_earlier_choice_keeps_cancel_focused() {
    for form in [false, true] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 164.0))
            .build_ui(|ui| {
                let palette = Palette::brand(Mode::Dark);
                ViewTheme::new(palette, Density::Touch, Motion::Reduced).apply(ui.style_mut());
                let opener = ui.add(Action::new(Id::unique("open"), "Open"));
                let choices = [
                    Choice::destructive(0, "Delete all selected files"),
                    Choice::new(1, "Move the selected files to a backup"),
                    Choice::cancel(2, "Cancel"),
                ];
                let title = "File conflict";
                let outcome = if form {
                    dialog::form(ui, &opener, true, title, &choices, |ui| {
                        ui.label("The folder contains matching names.");
                        true
                    })
                } else {
                    dialog::decide(ui, &opener, true, title, &choices)
                };
                assert_eq!(outcome, Outcome::Pending);
            });
        let dialog = host
            .get_by_role(if form {
                Role::AlertDialog
            } else {
                Role::Dialog
            })
            .rect();
        let initial = host.get_by_label("Cancel");
        assert!(
            initial.is_focused() && dialog.contains_rect(initial.rect()),
            "initial Cancel"
        );
        let first = "Delete all selected files";
        assert!(!dialog.contains_rect(host.get_by_label(first).rect()));
        host.event(Event::PointerMoved(dialog.center()));
        host.event(Event::MouseWheel {
            source: MouseWheelSource::Unknown,
            unit: MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 400.0),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
        });
        host.run();
        host.run();
        let cancel = host.get_by_label("Cancel");
        assert!(cancel.is_focused(), "wheel keeps keyboard focus");
        assert!(
            dialog.contains_rect(host.get_by_label(first).rect())
                && !dialog.contains_rect(cancel.rect()),
            "wheel reveals earlier command in {dialog:?} with Cancel at {:?}, form={form}",
            cancel.rect()
        );
    }
}
