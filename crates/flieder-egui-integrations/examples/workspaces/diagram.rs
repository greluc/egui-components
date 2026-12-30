use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, TextStyle, Ui};
use flieder_egui::{appearance, typography, workspace};

use crate::gallery::Gallery;

struct Chart<'a> {
    painter: &'a Painter,
    rect: Rect,
    text: Color32,
    line: Color32,
    accent: Color32,
    body: FontId,
    bold: FontId,
}

impl Chart<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.rect.lerp_inside(egui::vec2(x, y))
    }

    fn label(&self, x: f32, y: f32, label: &str) {
        self.painter.text(
            self.at(x, y),
            Align2::CENTER_CENTER,
            label,
            self.body.clone(),
            self.text,
        );
    }

    fn route(&self, points: &[(f32, f32)], ink: Color32) {
        let vertices = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.painter
            .add(Shape::line(vertices, Stroke::new(4.0, ink)));
    }

    fn timetable(&self) {
        let grid = Stroke::new(1.0, self.line);
        for (x, time) in [
            (0.23, "08:00"),
            (0.47, "08:10"),
            (0.71, "08:20"),
            (0.95, "08:30"),
        ] {
            self.label(x, 0.08, time);
            self.painter
                .line_segment([self.at(x, 0.15), self.at(x, 0.9)], grid);
        }
        for (y, station) in [
            (0.22, "Nordheim"),
            (0.42, "Lindenau"),
            (0.62, "Westfeld"),
            (0.82, "Südbach"),
        ] {
            self.label(0.11, y, station);
            self.painter
                .line_segment([self.at(0.23, y), self.at(0.95, y)], grid);
        }
        self.route(
            &[
                (0.23, 0.22),
                (0.41, 0.42),
                (0.5, 0.42),
                (0.66, 0.62),
                (0.72, 0.62),
                (0.89, 0.82),
            ],
            self.accent,
        );
        self.route(
            &[
                (0.23, 0.82),
                (0.43, 0.62),
                (0.52, 0.62),
                (0.74, 0.42),
                (0.92, 0.22),
            ],
            self.text,
        );
        self.label(0.37, 0.27, "N 421");
        self.label(0.28, 0.66, "G 82");
        let current = [self.at(0.42, 0.14), self.at(0.42, 0.89)];
        self.painter.extend(Shape::dashed_line(
            &current,
            Stroke::new(2.0, self.text),
            5.0,
            4.0,
        ));
        self.painter.circle(
            self.at(0.42, 0.42),
            7.0,
            self.accent,
            Stroke::new(2.0, self.text),
        );
        self.label(0.42, 0.94, "08:08");
    }

    fn plan(&self, app: &Gallery) {
        self.painter.text(
            self.at(0.04, 0.09),
            Align2::LEFT_CENTER,
            "Lindenau",
            self.bold.clone(),
            self.text,
        );
        self.route(&[(0.02, 0.48), (0.98, 0.48)], self.line);
        self.route(
            &[(0.2, 0.48), (0.32, 0.68), (0.7, 0.68), (0.82, 0.48)],
            self.line,
        );
        self.route(&[(0.36, 0.68), (0.46, 0.85), (0.85, 0.85)], self.line);
        self.route(
            &[(0.15, 0.48), (0.27, 0.28), (0.73, 0.28), (0.85, 0.48)],
            self.accent,
        );
        self.label(0.50, 0.21, if app.task == 4 { "N 421" } else { "1 420 mm" });
        for (y, name) in [
            (0.36, app.text("Gleis 1", "Track 1")),
            (0.56, app.text("Gleis 2", "Track 2")),
            (0.75, app.text("Gleis 3", "Track 3")),
        ] {
            self.label(0.36, y, name);
        }
        self.label(0.65, 0.90, app.text("Ladestraße", "Loading road"));
    }
}

pub(super) fn show(ui: &mut Ui, app: &Gallery) {
    let label = if app.task == 1 {
        app.text(
            "N 421 in Lindenau um 08:08 · G 82 in Gegenrichtung",
            "N 421 at Lindenau at 08:08 · G 82 in the opposite direction",
        )
    } else {
        app.text(
            "Gleis 1 · 1 420 mm · Ebene 0",
            "Track 1 · 1 420 mm · Layer 0",
        )
    };
    let height = (ui.clip_rect().bottom() - ui.cursor().top() - 48.0).clamp(210.0, 620.0);
    let visual = ui.visuals();
    let text = visual.text_color();
    let line = visual.weak_text_color();
    let accent = if app.task == 4 {
        appearance::colour(app.palette().success)
    } else {
        workspace::colours(ui).marker
    };
    let body = TextStyle::Body.resolve(ui.style());
    let bold = typography::semibold(ui.style());
    workspace::diagram(
        ui,
        ui.scope_id().with("diagram"),
        height,
        label,
        |painter, rect| {
            let chart = Chart {
                painter,
                rect,
                text,
                line,
                accent,
                body,
                bold,
            };
            if app.task == 1 {
                chart.timetable();
            } else {
                chart.plan(app);
            }
        },
    );
    workspace::diagram_caption(ui, label);
}
