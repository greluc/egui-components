use egui::{Align2, Color32, FontId, Id, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui};
use flieder_egui::{appearance::colour, typography, workspace};

use crate::{Gallery, tasks};

struct Scene<'a> {
    painter: &'a Painter,
    area: Rect,
    scale: f32,
    font: FontId,
    paper: Color32,
    plot: Color32,
    accent: Color32,
    line: Color32,
    muted: Color32,
    ink: Color32,
    signal: Color32,
}

pub(super) fn show(ui: &mut Ui, app: &Gallery, height: f32, caption: &str) {
    let palette = app.palette();
    let layers = workspace::colours(ui);
    let font = typography::semibold(ui.style());
    workspace::diagram(
        ui,
        Id::unique(("figure", app.task)),
        height,
        caption,
        |painter, area| {
            let scene = Scene {
                painter,
                area,
                scale: (area.width() / 1060.0).min(area.height() / 535.0),
                font,
                paper: colour(palette.panel),
                plot: layers.plot,
                accent: layers.marker,
                line: layers.grid,
                muted: colour(palette.secondary),
                ink: colour(palette.text),
                signal: colour(palette.warning),
            };
            match app.task {
                0 => scene.plan(app),
                1 => scene.chart(app.train),
                _ => scene.board(app.route),
            }
        },
    );
}

impl Scene<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.area.center() + egui::vec2(x - 530.0, y - 267.5) * self.scale
    }

    fn line(&self, path: &[Pos2], weight: f32, ink: Color32) {
        self.painter.add(Shape::line(
            path.to_vec(),
            Stroke::new(weight * self.scale, ink),
        ));
    }

    fn dashed(&self, path: &[Pos2], weight: f32, ink: Color32, dash: f32, gap: f32) {
        self.painter.extend(Shape::dashed_line(
            path,
            Stroke::new(weight * self.scale, ink),
            dash * self.scale,
            gap * self.scale,
        ));
    }

    fn text(&self, x: f32, y: f32, label: &str, ink: Color32) {
        let mut font = self.font.clone();
        font.size = 16.0 * self.scale;
        self.painter
            .text(self.at(x, y), Align2::CENTER_CENTER, label, font, ink);
    }

    fn sign(&self, centre: Pos2, w: f32, h: f32, edge: Color32) {
        let rect = Rect::from_center_size(centre, egui::vec2(w, h) * self.scale);
        self.painter.rect(
            rect,
            3,
            self.paper,
            Stroke::new(self.scale * 1.5, edge),
            StrokeKind::Inside,
        );
    }

    fn ring(&self, p: Pos2, r: f32, c: Color32) {
        self.painter.circle(
            p,
            r * self.scale,
            self.plot,
            Stroke::new(2.5 * self.scale, c),
        );
    }

    fn switches(&self, xs: [f32; 4]) {
        for (x, name) in xs.into_iter().zip(["W1", "W2", "W3", "W4"]) {
            self.ring(self.at(x, 253.0), 7.0, self.muted);
            self.text(x, 287.0, name, self.muted);
        }
        self.text(72.0, 221.0, "Nordheim", self.muted);
        self.text(987.0, 221.0, "Westfeld", self.muted);
        self.sign(self.at(541.0, 174.0), 370.0, 32.0, self.line);
        self.text(541.0, 174.0, "Lindenau", self.muted);
    }

    fn bend(&self, points: [(f32, f32); 4]) -> Vec<Pos2> {
        let [start, b, c, end] = points.map(|(x, y)| self.at(x, y));
        (0..=32u8)
            .map(|i| {
                let t = f32::from(i) / 32.0;
                let mid = b.lerp(c, t);
                start
                    .lerp(b, t)
                    .lerp(mid, t)
                    .lerp(mid.lerp(c.lerp(end, t), t), t)
            })
            .collect()
    }

    fn plan(&self, app: &Gallery) {
        let mut top = self.bend([(155., 253.), (221., 253.), (192., 137.), (296., 137.)]);
        top.extend(self.bend([(772., 137.), (867., 137.), (854., 253.), (912., 253.)]));
        let mut bottom = self.bend([(207., 253.), (278., 253.), (240., 369.), (345., 369.)]);
        bottom.extend(self.bend([(724., 369.), (819., 369.), (792., 253.), (866., 253.)]));
        let mut yard = self.bend([(345., 369.), (415., 369.), (387., 461.), (490., 461.)]);
        yard.push(self.at(907., 461.));
        let tracks = [
            top,
            vec![self.at(0., 253.), self.at(1060., 253.)],
            bottom,
            yard,
        ];
        for track in &tracks {
            self.dashed(track, 24., self.line, 4., 9.);
            self.line(track, 14., self.muted);
            self.line(track, 8., self.paper);
        }
        if let Some(selected) = tracks.get(app.track) {
            self.line(selected, 5., self.accent);
        }
        let (x, end, y) = match app.track {
            0 => (296., 772., 94.),
            1 => (207., 866., 210.),
            _ => (345., 724., 326.),
        };
        self.line(&[self.at(x, y), self.at(end, y)], 1.8, self.accent);
        for at in [x, end] {
            self.line(&[self.at(at, y - 8.), self.at(at, y + 8.)], 2., self.accent);
        }
        let length = tasks::LENGTHS.get(app.track).copied().unwrap_or_default();
        self.sign(self.at(x.midpoint(end), y), 202., 34., self.accent);
        self.text(
            x.midpoint(end),
            y,
            &format!("{} · {length}", tasks::track(app)),
            self.accent,
        );
        self.switches([155., 207., 866., 912.]);
        self.line(&[self.at(907., 449.), self.at(907., 473.)], 5., self.muted);
        self.text(
            839.,
            431.,
            app.text("Ladestraße", "Loading road"),
            self.muted,
        );
        self.line(
            &[
                self.at(40., 470.),
                self.at(40., 478.),
                self.at(140., 478.),
                self.at(140., 470.),
            ],
            2.,
            self.muted,
        );
        self.text(90., 499., "300 mm", self.muted);
    }

    fn board(&self, route: usize) {
        let paths = [
            [
                self.at(170., 253.),
                self.at(286., 137.),
                self.at(774., 137.),
                self.at(890., 253.),
            ],
            [
                self.at(0., 253.),
                self.at(230., 253.),
                self.at(830., 253.),
                self.at(1060., 253.),
            ],
            [
                self.at(230., 253.),
                self.at(346., 369.),
                self.at(714., 369.),
                self.at(830., 253.),
            ],
        ];
        self.line(
            &[
                self.at(398., 369.),
                self.at(488., 459.),
                self.at(891., 459.),
            ],
            6.,
            self.muted,
        );
        for path in &paths {
            self.line(path, 6., self.muted);
        }
        if let Some(active) = paths.get(route) {
            self.line(active, 20., self.accent.gamma_multiply(0.18));
            self.line(active, 6., self.accent);
        }
        self.switches([170., 230., 830., 890.]);
        for (i, (y, name)) in [(137., "N 421"), (253., "G 82")].into_iter().enumerate() {
            let ink = if i == route { self.accent } else { self.muted };
            self.sign(self.at(530., y), 152., 44., ink);
            self.text(530., y, name, ink);
            let sign = if i == 0 { 1.0 } else { -1.0 };
            self.painter.arrow(
                self.at(40.0f32.mul_add(sign, 530.), y),
                egui::vec2(sign * 18. * self.scale, 0.),
                Stroke::new(2. * self.scale, ink),
            );
        }
        for (x, y, label) in [
            (321., 101., "P 1"),
            (720., 101., "N 1"),
            (321., 219., "P 2"),
            (720., 219., "N 2"),
        ] {
            self.sign(self.at(x, y), 72., 28., self.line);
            self.painter
                .circle_filled(self.at(x - 22., y), 5. * self.scale, self.signal);
            self.text(x + 7., y, label, self.ink);
        }
    }

    fn chart(&self, train: usize) {
        self.painter.rect_filled(self.area, 0, self.plot);
        let point = |minute: f32, station: f32| {
            self.at(minute.mul_add(28., 173.), station.mul_add(116., 90.))
        };
        for minute in 0..=30u8 {
            let m = f32::from(minute);
            let major = minute % 5 == 0;
            self.line(
                &[point(m, -0.1), point(m, 3.2)],
                if major { 1.8 } else { 0.8 },
                self.line,
            );
            if major {
                self.text(
                    m.mul_add(28., 173.),
                    50.,
                    &format!("08:{minute:02}"),
                    self.muted,
                );
            }
        }
        for (s, name) in [0., 1., 2., 3.]
            .into_iter()
            .zip(["Nordheim", "Lindenau", "Westfeld", "Südbach"])
        {
            self.line(&[point(0., s), point(30., s)], 1.8, self.muted);
            self.text(82., s.mul_add(116., 90.), name, self.ink);
        }
        let trains: [&[(f32, f32)]; 3] = [
            &[
                (0., 0.),
                (7., 1.),
                (11., 1.),
                (16., 2.),
                (18., 2.),
                (25., 3.),
            ],
            &[
                (1., 3.),
                (7., 2.),
                (9., 2.),
                (14., 1.),
                (17., 1.),
                (26., 0.),
            ],
            &[(18., 0.), (24., 1.), (26., 1.), (30., 2.)],
        ];
        for (i, ((path, name), (x, y))) in trains
            .into_iter()
            .zip(tasks::TRAINS)
            .zip([(225., 151.), (242., 348.), (702., 153.)])
            .enumerate()
        {
            let points: Vec<_> = path.iter().map(|&(m, s)| point(m, s)).collect();
            let ink = if i == train { self.accent } else { self.muted };
            if i == train {
                self.line(&points, 5., ink);
            } else {
                self.dashed(&points, 3., ink, 9., 5.);
            }
            for p in points {
                self.ring(p, 6., ink);
            }
            self.text(x, y, name, ink);
        }
        self.dashed(&[point(8., -0.18), point(8., 3.2)], 2., self.ink, 6., 6.);
        for s in [1., 2.] {
            self.ring(point(8., s), 9., self.ink);
        }
        self.text(397., 491., "08:08", self.ink);
    }
}
