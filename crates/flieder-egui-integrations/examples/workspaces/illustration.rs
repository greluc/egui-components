use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    Ui,
};

use crate::vehicle::{Shape as Body, Vehicle};

const STEEL: Color32 = Color32::from_rgb(63, 73, 81);
const INK: Color32 = Color32::from_rgb(34, 42, 49);
const GLASS: Color32 = Color32::from_rgb(104, 143, 156);
const IVORY: Color32 = Color32::from_rgb(247, 223, 174);
const ROOF: Color32 = Color32::from_rgb(158, 167, 174);
const RED: Color32 = Color32::from_rgb(156, 39, 41);

pub(super) fn preview(ui: &mut Ui, car: Vehicle, height: f32) {
    let (area, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    draw(ui.painter(), area, car);
}

pub(super) fn draw(painter: &Painter, area: Rect, car: Vehicle) {
    card(painter, area, car, 0.);
}

pub(super) fn card(painter: &Painter, mut area: Rect, car: Vehicle, reserved: f32) {
    if !area.is_positive() || !area.intersects(painter.clip_rect()) {
        return;
    }
    let paper = Color32::from_rgb(239, 242, 241);
    painter.rect_filled(area, 4, paper);
    area.max.x -= reserved.min(area.width() * 0.22);
    let span = match car.shape {
        Body::Coach => 350.,
        Body::Goods => 182.,
        Body::Diesel | Body::Ocean => 218.,
        Body::Express => 312.,
        Body::Railbus => 230.,
        Body::Electric | Body::Red | Body::Tank => 266.,
    };
    let scale = (area.width() / (span + 38.)).min(area.height() / 101.);
    let origin = area.center() - egui::vec2(span * 0.5, 50.) * scale;
    let art = Drawing {
        p: painter.with_clip_rect(area),
        origin,
        scale,
        span,
    };
    art.chassis(car.shape);
    match car.shape {
        Body::Diesel | Body::Ocean => art.shunter(car.shape),
        Body::Goods => art.van(),
        Body::Tank => art.tanker(),
        Body::Express | Body::Electric | Body::Red | Body::Railbus | Body::Coach => {
            art.carriage(car.shape);
        }
    }
    let y = if matches!(car.shape, Body::Coach | Body::Railbus) {
        62.
    } else {
        63.
    };
    art.p.text(
        art.at(span * 0.5, y),
        Align2::CENTER_CENTER,
        car.number,
        FontId::proportional(6.5 * scale),
        if matches!(car.shape, Body::Tank | Body::Coach) {
            INK
        } else {
            Color32::WHITE
        },
    );
}

struct Drawing {
    p: Painter,
    origin: Pos2,
    scale: f32,
    span: f32,
}

impl Drawing {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + egui::vec2(x, y) * self.scale
    }

    fn block(&self, x: f32, y: f32, w: f32, h: f32, fill: Color32) {
        self.p.rect_filled(
            Rect::from_min_size(self.at(x, y), egui::vec2(w, h) * self.scale),
            CornerRadius::ZERO,
            fill,
        );
    }

    fn trace(&self, points: &[(f32, f32)], width: f32, colour: Color32) {
        self.p.add(Shape::line(
            points.iter().map(|&(x, y)| self.at(x, y)).collect(),
            Stroke::new(width * self.scale, colour),
        ));
    }

    fn chassis(&self, body: Body) {
        self.block(-12., 88., self.span + 24., 2., ROOF);
        self.block(0., 70., self.span, 6., INK);
        self.block(-6., 72., self.span + 12., 2., STEEL);
        self.block(self.span * 0.34, 76., self.span * 0.32, 8., STEEL);
        for centre in [33., self.span - 33.] {
            self.block(centre - 21., 75., 42., 7., STEEL);
            let wheels: &[f32] = match body {
                Body::Goods | Body::Railbus => &[0.],
                Body::Express => &[-17., 0., 17.],
                Body::Diesel
                | Body::Ocean
                | Body::Electric
                | Body::Red
                | Body::Coach
                | Body::Tank => &[-13., 13.],
            };
            for dx in wheels {
                let point = self.at(centre + dx, 81.);
                for (radius, fill) in [(7., INK), (4.5, ROOF), (3., STEEL), (1.2, INK)] {
                    self.p.circle_filled(point, radius * self.scale, fill);
                }
            }
            for n in 0..4u8 {
                self.block(f32::from(n).mul_add(4., centre - 7.), 76., 2., 4., ROOF);
            }
        }
    }

    fn window(&self, x: f32, width: f32) {
        self.block(x, 35., width, 17., INK);
        self.block(x + 1.5, 36.5, width - 3., 14., GLASS);
        self.trace(&[(x + 3., 46.), (x + width - 4., 38.)], 1.3, ROOF);
    }

    fn shunter(&self, shape: Body) {
        let (body, trim) = if shape == Body::Ocean {
            (Color32::from_rgb(11, 84, 96), IVORY)
        } else {
            (RED, RED)
        };
        self.block(4., 43., self.span - 8., 27., body);
        self.block(4., 43., self.span - 8., 10., trim);
        self.block(4., 41., self.span - 8., 2., STEEL);
        for x in [15., 39., 64., 148., 174.] {
            for y in 0..7u8 {
                self.block(x, f32::from(y).mul_add(2., 49.), 19., 1., INK);
            }
            self.block(x + 21., 46., 1., 21., STEEL);
        }
        self.block(90., 30., 50., 40., body);
        self.block(90., 30., 50., 23., trim);
        self.block(87., 26., 56., 5., ROOF);
        self.block(97., 23., 27., 3., STEEL);
        self.window(93., 19.);
        self.window(116., 19.);
        self.block(1., 67., self.span - 2., 2., IVORY);
        for x in [1., self.span - 9.] {
            self.trace(
                &[(x, 70.), (x, 49.), (x + 7., 49.), (x + 7., 70.)],
                1.5,
                INK,
            );
        }
    }

    fn carriage(&self, body: Body) {
        let colour = match body {
            Body::Electric => Color32::from_rgb(44, 94, 67),
            Body::Coach => Color32::from_rgb(187, 193, 195),
            Body::Red => Color32::from_rgb(211, 43, 38),
            Body::Diesel
            | Body::Express
            | Body::Ocean
            | Body::Railbus
            | Body::Goods
            | Body::Tank => RED,
        };
        let w = self.span;
        self.block(6., 24., w - 12., 7., ROOF);
        self.block(1., 30., w - 2., 40., colour);
        if body == Body::Express {
            self.block(1., 30., w - 2., 25., IVORY);
        }
        if body == Body::Railbus {
            self.block(1., 54., w - 2., 2., IVORY);
        }
        if matches!(body, Body::Coach | Body::Railbus) {
            let count = if body == Body::Coach { 13 } else { 9 };
            let spacing = (w - 14.) / f32::from(count);
            for k in 0u8..count {
                self.window(f32::from(k).mul_add(spacing, 8.), spacing - 5.);
            }
            for x in [6., w - 29.] {
                self.trace(
                    &[(x, 69.), (x, 31.), (x + 22., 31.), (x + 22., 69.)],
                    1.,
                    STEEL,
                );
            }
        } else {
            for x in [8., w - 28.] {
                self.window(x, 20.);
            }
            for x in [34., w - 50.] {
                self.window(x, 16.);
                self.trace(
                    &[(x, 53.), (x, 69.), (x + 16., 69.), (x + 16., 53.)],
                    1.,
                    INK,
                );
            }
            for i in 0..6u8 {
                self.block(63., f32::from(i).mul_add(3., 36.), w - 126., 1.5, STEEL);
            }
            if body != Body::Red {
                for x in [43., w - 83.] {
                    self.trace(
                        &[
                            (x, 24.),
                            (x + 25., 14.),
                            (x + 9., 7.),
                            (x + 30., 7.),
                            (x + 40., 14.),
                            (x + 21., 24.),
                        ],
                        1.8,
                        RED,
                    );
                    self.block(x + 4., 5., 31., 2., INK);
                }
            }
        }
        self.block(0., 69., w, 2., STEEL);
    }

    fn van(&self) {
        let wood = Color32::from_rgb(139, 74, 47);
        self.block(3., 26., self.span - 6., 44., wood);
        self.block(0., 21., self.span, 6., STEEL);
        for i in 0..10u8 {
            self.block(3., f32::from(i).mul_add(4., 29.), self.span - 6., 0.9, INK);
        }
        for x in [3., 32., 60., 119., 148., 176.] {
            self.block(x, 26., 3., 44., INK);
        }
        self.block(65., 30., 52., 39., wood);
        for x in [5., 121.] {
            self.trace(&[(x, 68.), (x + 54., 28.)], 2., INK);
        }
    }

    fn tanker(&self) {
        let tank = Rect::from_min_max(self.at(7., 23.), self.at(self.span - 7., 69.));
        self.p.rect(
            tank,
            16,
            Color32::from_gray(200),
            Stroke::new(self.scale, STEEL),
            StrokeKind::Inside,
        );
        self.block(24., 30., self.span - 48., 4., Color32::WHITE);
        for x in [44., self.span - 50.] {
            self.block(x, 23., 5., 47., STEEL);
        }
        self.block(110., 17., 46., 6., STEEL);
        for x in [125., 141.] {
            self.block(x, 14., 2., 43., INK);
        }
        for i in 0..8u8 {
            self.block(125., f32::from(i).mul_add(5., 16.), 16., 1., INK);
        }
    }
}
