//! A seek belongs to the source interval on which it began.

use egui::accesskit::Role;
use egui::{Event, Id, Memory, Modifiers, PointerButton, Pos2, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Change, InvalidScale, Scale};
use flieder_egui::preview::{Playback, Timeline, Transport};

struct Media {
    duration: Option<Scale>,
    requests: Vec<Transport>,
    track: Option<Id>,
    volume: Option<Id>,
}

fn draw(ui: &mut Ui, media: &mut Media) -> Result<(), InvalidScale> {
    let playback =
        Playback::new(Id::unique("media"), "Play", "Repeat")
            .volume("Volume", 0.5, &|v| format!("{v}"));
    let playback = playback.try_volume_steps(0.001, 0.1, 0.25)?;
    let output = playback.show_with_response(
        ui,
        false,
        false,
        media.duration.map(|scale| Timeline {
            scale,
            position: 0.0,
            name: "Position",
            seekable: true,
            format: &|v| format!("{v} s"),
        }),
    );
    media.track = output.timeline.map(|track| track.id);
    media.volume = output.volume.map(|volume| volume.id);
    if let Some(request) = output.request {
        media.requests.push(request);
    }
    Ok(())
}

const fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn replacing_or_removing_the_timeline_cancels_the_preview() -> Result<(), InvalidScale> {
    let original = Scale::try_with_steps(0.0..=0.5, 0.001, 1.0, 5.0)?;
    let longer = Scale::try_with_steps(0.0..=7200.0, 0.001, 5.0, 30.0)?;
    for replacement in [Some(longer), None] {
        let media = Media {
            duration: Some(original),
            requests: Vec::new(),
            track: None,
            volume: None,
        };
        let mut host = Harness::builder().build_ui_state(
            |ui, state| assert!(draw(ui, state).is_ok(), "finite volume steps"),
            media,
        );
        let id = host.state().track;
        let volume_id = host.state().volume;
        let volume = host.get_by_role_and_label(Role::Slider, "Volume");
        assert_eq!(
            volume.accesskit_node().data().numeric_value_jump(),
            Some(0.25),
            "volume page"
        );
        let pos = host
            .get_by_role_and_label(Role::Slider, "Position")
            .rect()
            .center();
        host.event(button(pos, true));
        host.step();
        assert_eq!(
            host.state().requests,
            [Transport::Seek(Change::Preview(0.25))],
            "short preview"
        );
        assert_eq!(host.ctx.memory(Memory::focused), id, "real track focus");
        host.state_mut().duration = replacement;
        host.step();
        host.event(button(pos, false));
        host.run();
        assert_eq!(
            host.state().requests,
            [
                Transport::Seek(Change::Preview(0.25)),
                Transport::Seek(Change::Revert)
            ],
            "no stale release"
        );
        assert_eq!(host.state().volume, volume_id, "stable companion track");
        assert_eq!(
            host.state().track,
            replacement.and(id),
            "unknown duration hides the track"
        );
    }
    Ok(())
}
