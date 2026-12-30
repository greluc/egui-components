//! Geometry, focus and accessible captions in a responsive form.

use egui::accesskit::{Invalid, Role};
use egui::{Event, Id, Key, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::inputs::{Choice, Choices, Edit, Number, ShortcutField};
use flieder_egui::{Density, LabelPosition, Motion, ViewTheme};

const GERMAN: [&str; 4] = ["Position", "Radius", "Ebene", "Tastenkürzel"];
const ENGLISH: [&str; 4] = ["Position", "Radius", "Layer", "Shortcut"];
const ROLES: [Role; 4] = [
    Role::TextInput,
    Role::TextInput,
    Role::ComboBox,
    Role::Button,
];

struct Form {
    share: f32,
    edge: f32,
    labels: [&'static str; 4],
    draft: String,
    measurement: String,
}

impl Form {
    fn new(share: f32) -> Self {
        Self {
            share,
            edge: 0.0,
            labels: GERMAN,
            draft: String::new(),
            measurement: "1".to_owned(),
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        let gap = ui.spacing().item_spacing.x;
        self.edge = (ui.available_width() - gap).mul_add(self.share, ui.cursor().left() + gap);
        let [name, number, list, key] = self.labels;
        let column = LabelPosition::Column(self.share);
        let item = Edit::new(Id::unique("item"), name).label_position(column);
        let edit = item.show_editor(ui, &mut self.draft, "");
        assert_eq!(edit.response.id, item.target().id(), "actual text editor");
        let field = Number::unbounded(Id::unique("radius"), number)
            .unit("mm")
            .label_position(column);
        let out = field.show_response(
            ui,
            &mut self.measurement,
            1.0,
            |s| s.parse().ok(),
            |n| n.to_string(),
        );
        assert_eq!(out.response.id, field.target().id(), "actual number editor");
        let options = [Choice::new(0, "A")];
        let _combo = Choices::new(Id::unique("layer"), list, &options)
            .label_position(column)
            .combo(ui, 0);
        let _shortcut = ShortcutField::new(Id::unique("key"), key, "F2")
            .label_position(column)
            .show(ui, "F3", Ok::<_, ()>);
    }
}

fn check_form(host: &Harness<'_, Form>, stacked: bool) {
    let case = host.state();
    let mut previous = 0.0;
    for (role, label) in ROLES.into_iter().zip(case.labels) {
        let control = host.get_by_role_and_label(role, label).rect();
        let caption = host.get_by_role_and_label(Role::Label, label).rect();
        assert!(control.top() >= previous, "visible order of {label}");
        previous = control.bottom();
        if stacked {
            assert!(caption.bottom() <= control.top(), "stacked {label}");
        } else {
            assert!(
                (control.left() - case.edge).abs() < 1.0,
                "column {label} {control:?}"
            );
            assert!(caption.right() <= control.left(), "no overlap for {label}");
            let painted = host.output().shapes.iter().any(|entry| {
                matches!(&entry.shape, Shape::Rect(surface)
                    if (surface.rect.left() - control.left()).abs() < 1.0
                        && surface.rect.contains(control.center()))
            });
            assert!(painted, "paint and accessibility edge {label}");
        }
    }
}

#[test]
fn shared_column_aligns_all_four_controls() {
    for share in [0.4, 0.6] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(480.0, 360.0))
            .build_ui_state(|ui, form: &mut Form| form.show(ui), Form::new(share));
        host.key_press(Key::Tab);
        host.run();
        host.event(Event::Text("ü".into()));
        host.run();
        for labels in [GERMAN, ENGLISH] {
            host.state_mut().labels = labels;
            for width in [480.0, 180.0, 480.0] {
                host.set_size(egui::vec2(width, 360.0));
                host.run();
                check_form(&host, width < 300.0);
                assert!(
                    Edit::new(Id::unique("item"), "Text")
                        .target()
                        .has_focus(&host.ctx),
                    "same editor"
                );
                assert_eq!(host.state().draft, "ü", "draft retained");
            }
        }
        for (role, label) in ROLES.into_iter().zip(ENGLISH).skip(1) {
            host.key_press(Key::Tab);
            host.run();
            for width in [180.0, 480.0] {
                host.set_size(egui::vec2(width, 360.0));
                host.run();
                assert!(
                    host.get_by_role_and_label(role, label).is_focused(),
                    "stable {label} while resizing"
                );
            }
        }
    }
}

fn check_theme(theme: ViewTheme) {
    let builder = Harness::builder().with_size(egui::vec2(640.0, 400.0));
    #[cfg(feature = "noto-sans")]
    let builder = builder.with_context_setup(|context| {
        let mut fonts = egui::FontDefinitions::default();
        flieder_egui::typography::install(&mut fonts);
        context.set_fonts(fonts);
    });
    let mut host = builder.build_ui_state(
        move |ui, state: &mut Form| {
            theme.scope(ui, Id::unique("form"), |ui| state.show(ui));
        },
        Form::new(0.4),
    );
    for size in [egui::vec2(640.0, 400.0), egui::vec2(1280.0, 800.0)] {
        host.set_size(size);
        for scale in [1.0, 1.5, 2.0] {
            host.set_pixels_per_point(scale);
            for labels in [GERMAN, ENGLISH] {
                host.state_mut().labels = labels;
                host.run();
                check_form(&host, false);
            }
        }
    }
}

#[test]
fn accessible_and_painted_edges_match_at_each_scale() {
    let mut system = Palette::brand(Mode::DarkContrast);
    system.control = system.canvas;
    system.accent = system.text;
    system.border = Rgb::new(204, 192, 226);
    let palettes = Mode::ALL.into_iter().map(Palette::brand).chain([system]);
    for palette in palettes {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for motion in [Motion::Standard, Motion::Reduced] {
                check_theme(ViewTheme::new(palette, density, motion));
            }
        }
    }
}

#[test]
fn long_captions_and_invalid_shares_stack_safely() {
    for share in [f32::NAN, f32::INFINITY, -1.0, 0.0, 1.0, 1.5, 0.4] {
        let mut form = Form::new(share);
        if share > 0.0 && share < 1.0 {
            form.labels = [
                "Position innerhalb des ausgewählten Bereichs",
                "Radius der zugehörigen Rundung",
                "Current layer in the selected document",
                "Shortcut to open the selected document",
            ];
        }
        let host = Harness::builder()
            .with_size(egui::vec2(480.0, 360.0))
            .build_ui_state(|ui, form: &mut Form| form.show(ui), form);
        check_form(&host, true);
    }
}

#[test]
fn beside_read_only_multiline_keeps_validation() {
    let host = Harness::builder()
        .with_size(egui::vec2(480.0, 360.0))
        .build_ui(|ui| {
            Edit::new(Id::unique("note"), "Note")
                .side_label()
                .multiline(2)
                .hint("Hint")
                .error(Some("Correction"))
                .read_only(ui, "a\nb");
            Number::unbounded(Id::unique("value"), "Value")
                .side_label()
                .read_only(ui, 2.0, |v| v.to_string());
            Edit::new(Id::unique("more"), "Additional details about the selection")
                .side_label()
                .read_only(ui, "—");
        });
    let text = host.get_by_role_and_label(Role::MultilineTextInput, "Note");
    assert!(text.accesskit_node().data().is_read_only(), "immutable");
    assert_eq!(
        text.accesskit_node().data().description(),
        Some("Hint\nCorrection"),
        "hint and error"
    );
    assert_eq!(
        text.accesskit_node().data().invalid(),
        Some(Invalid::True),
        "invalid"
    );
    for (role, label) in [
        (Role::MultilineTextInput, "Note"),
        (Role::TextInput, "Value"),
    ] {
        assert!(
            host.get_by_role_and_label(Role::Label, label)
                .rect()
                .right()
                <= host.get_by_role_and_label(role, label).rect().left(),
            "beside {label}"
        );
    }
    let long = "Additional details about the selection";
    assert!(
        host.get_by_role_and_label(Role::Label, long)
            .rect()
            .bottom()
            <= host
                .get_by_role_and_label(Role::TextInput, long)
                .rect()
                .top(),
        "above editor"
    );
}

#[test]
fn the_side_caption_stays_centred_on_a_single_control() {
    for position in [LabelPosition::Beside, LabelPosition::Column(0.4)] {
        let host = Harness::builder()
            .with_size(egui::vec2(480.0, 360.0))
            .build_ui(|ui| {
                let _palette = flieder_egui::appearance::brand(
                    ui.style_mut(),
                    Mode::Dark,
                    Density::Touch,
                    Motion::Reduced,
                );
                let options = [Choice::new(0, "First"), Choice::new(1, "Second")];
                let _choice = Choices::new(Id::unique("layer"), "Layer", &options)
                    .label_position(position)
                    .combo(ui, 0);
            });
        let caption = host.get_by_role_and_label(Role::Label, "Layer").rect();
        let control = host.get_by_role_and_label(Role::ComboBox, "Layer").rect();
        assert!(
            (caption.center().y - control.center().y).abs() <= 1.0,
            "{position:?} {caption:?} next to {control:?}"
        );
    }
}
