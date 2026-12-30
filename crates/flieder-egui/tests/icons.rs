//! Typed outlines drawn in the current text colour.

#![cfg(feature = "icons")]

use egui::accesskit::Role;
use egui::{Color32, Id, Key, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::icons::{Icon, IconSize, Turn};

#[test]
fn workspace_roles_select_their_tabler_outlines() {
    for (icon, name) in [
        (Icon::Browse, "folder"),
        (Icon::Compare, "file-diff"),
        (Icon::Query, "database-search"),
        (Icon::Language, "language"),
        (Icon::Tags, "tags"),
        (Icon::Search, "search"),
        (Icon::Object, "cube"),
        (Icon::Sound, "volume"),
        (Icon::Person, "user"),
        (Icon::NewWindow, "app-window"),
    ] {
        assert!(Icon::ALL.contains(&icon), "unregistered role {icon:?}");
        let class = format!("icon-tabler-{name}\"");
        let svg = str::from_utf8(icon.svg()).unwrap_or_default();
        assert!(svg.contains(&class), "{icon:?} should use {name}");
    }
}

#[test]
fn the_complete_register_uses_scalable_outline_artwork() {
    assert_eq!(Icon::ALL.len(), 54, "common interface register");
    for &icon in Icon::ALL {
        let data = str::from_utf8(icon.svg()).unwrap_or_default();
        for token in [
            "viewBox=\"0 0 24 24\"",
            "stroke-width=\"2\"",
            "currentColor",
            "stroke-linecap=\"round\"",
            "stroke-linejoin=\"round\"",
        ] {
            assert!(data.contains(token), "{icon:?} {token}");
        }
        for (size, width) in [
            (IconSize::Small, 16),
            (IconSize::Medium, 20),
            (IconSize::Large, 24),
        ] {
            let image = icon.rasterize(size, 1.0);
            assert!(
                image.is_ok_and(|image| image.resolution() == [width, width]
                    && image.pixels().iter().any(|pixel| pixel.a() > 0)),
                "{icon:?}"
            );
        }
    }
}

#[test]
fn accessible_icon_only_action_and_rotated_decoration() {
    let mut host = Harness::builder().build_ui_state(
        |ui, fired: &mut usize| {
            ui.visuals_mut().override_text_color = Some(Color32::GREEN);
            let id = Id::unique("more");
            if let Ok(button) = Icon::MoreActions.button(ui, id, "More actions", IconSize::Medium)
                && button.clicked()
            {
                *fired += 1;
            }
            let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(24.0), egui::Sense::hover());
            assert!(
                Icon::Submenu
                    .paint(ui, rect.center(), IconSize::Large, Turn::Clockwise)
                    .is_ok(),
                "paint"
            );
        },
        0,
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Button, "More actions")
            .is_focused(),
        "named"
    );
    assert!(
        host.output()
            .shapes
            .iter()
            .any(|shape| matches!(&shape.shape, Shape::Mesh(mesh) if
        mesh.vertices.iter().all(|v| v.color == Color32::GREEN) &&
        mesh.vertices.first().is_some_and(|v| v.pos.x > mesh.calc_bounds().center().x))),
        "rotated and tinted"
    );
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(*host.state(), 1, "one keyboard activation");
}
