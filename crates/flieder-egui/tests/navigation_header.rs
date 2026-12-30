//! A decorative mark shares the header with labelled workspaces and ordinary actions.

#[path = "navigation_header/mark_gap.rs"]
mod mark_gap;

use egui::accesskit::Role;
use egui::load::SizedTexture;
use egui::{Id, Key, Shape, TextureId, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::workspace::NavigationHeader;
use flieder_egui::{Action, Density, Motion, appearance};

const MARK: TextureId = TextureId::User(42);

fn draw(ui: &mut Ui, current: &mut u8, density: Density, mode: Mode) {
    let _palette = appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
    let header =
        NavigationHeader::new("Studio", "Lokal").mark(SizedTexture::new(MARK, [36.0, 24.0]));
    show(ui, current, header);
}

fn show(ui: &mut Ui, current: &mut u8, header: NavigationHeader<'_>) {
    let tabs = [
        Item::tab(1, "Dokumente durchsuchen"),
        Item::tab(2, "Übersetzungen vergleichen"),
    ];
    let save = Action::new(Id::unique("save"), "Speichern");
    let (event, _) = header.show(
        ui,
        Bar::new(Id::unique("views"), "Ansichten", &tabs),
        *current,
        save.width(ui),
        |ui| ui.add(save),
    );
    if let Some(Event::Select(key)) = event {
        *current = key;
    }
}

#[test]
fn the_mark_and_wordmark_leave_room_for_navigation_status_and_commands() {
    for mode in Mode::ALL {
        let host = Harness::builder()
            .with_size([1280.0, 240.0])
            .with_pixels_per_point(1.5)
            .build_ui_state(|ui, key| draw(ui, key, Density::Comfortable, mode), 1);
        let title = host.get_by_label("Studio").rect();
        let first = host
            .get_by_role_and_label(Role::Tab, "Dokumente durchsuchen")
            .rect();
        let last = host
            .get_by_role_and_label(Role::Tab, "Übersetzungen vergleichen")
            .rect();
        let status = host.get_by_label("Lokal").rect();
        let button = host.get_by_label("Speichern").rect();
        assert!(
            host.output().shapes.iter().any(|clip| {
                matches!(&clip.shape, Shape::Rect(image)
                if image.brush.as_ref().is_some_and(|brush| brush.fill_texture_id == MARK)
                    && image.rect.right() < title.left()
                    && clip.clip_rect.contains_rect(image.rect))
            }),
            "visible decorative mark before the name"
        );
        assert!(
            title.right() < first.left() && last.right() < status.left(),
            "separate slots"
        );
        assert!(
            status.right() < button.left() && button.right() <= 1280.0,
            "command fits"
        );
        for rect in [title, first, last, status] {
            assert!(
                button.y_range().contains(rect.center().y),
                "single row in {mode:?}"
            );
        }
    }
}

#[test]
fn navigation_reflows_with_keyboard_focus_and_retains_touch_targets() {
    let mut host = Harness::builder()
        .with_size([1280.0, 300.0])
        .build_ui_state(|ui, key| draw(ui, key, Density::Touch, Mode::Dark), 1);
    host.get_by_label("Dokumente durchsuchen").focus();
    host.run();
    host.set_size(egui::vec2(540.0, 300.0)).run();
    let first = host.get_by_label("Dokumente durchsuchen");
    let button = host.get_by_label("Speichern").rect();
    assert!(first.is_focused(), "stable focus on the new row");
    assert!(
        first.rect().top() >= button.bottom(),
        "commands keep their row"
    );
    assert!(
        first.rect().height() >= 48.0 && button.height() >= 48.0,
        "touch targets"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(*host.state(), 2);
    assert!(
        host.get_by_label("Übersetzungen vergleichen").is_focused(),
        "arrow moves focus"
    );
}

#[test]
fn an_oversized_mark_leaves_the_name_and_disabled_command_readable() {
    use egui_kittest::kittest::NodeT;

    let host = Harness::builder().with_size([320.0, 400.0]).build_ui(|ui| {
        let _palette = appearance::brand(
            ui.style_mut(),
            Mode::LightContrast,
            Density::Comfortable,
            Motion::Reduced,
        );
        ui.style_mut().override_font_id = Some(egui::FontId::proportional(26.0));
        let tabs = [Item::tab(1, "Übersicht"), Item::tab(2, "Dokumente")];
        let save = Action::new(Id::unique("save"), "Speichern");
        let _result = NavigationHeader::new("Studio", "")
            .mark(SizedTexture::new(MARK, [320.0, 48.0]))
            .show(
                ui,
                Bar::new(Id::unique("areas"), "Bereiche", &tabs),
                1,
                save.width(ui),
                |ui| ui.add_enabled(false, save),
            );
    });
    let name = host.get_by_label("Studio").rect();
    let command = host.get_by_label("Speichern");
    assert!(
        command.accesskit_node().data().is_disabled(),
        "disabled command"
    );
    assert!(
        !command.rect().intersects(name),
        "name and command remain separate"
    );
    assert!(command.rect().right() <= 320.0, "wrapped command fits");
    assert!(
        host.get_by_role(Role::TabList).rect().top() >= command.rect().bottom(),
        "navigation stays below"
    );
    assert!(
        !host.output().shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Rect(image) if image.fill_texture_id() == MARK)
        }),
        "no clipped artwork"
    );
}
