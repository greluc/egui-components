use egui::emath::Rangef;

use super::{Column, viewport};

pub(super) enum Widths {
    Equal(f32),
    Weighted(Vec<Rangef>),
}

impl Widths {
    pub(super) fn new(columns: &[Column<'_>], width: f32, gap: f32, minimum: f32) -> Self {
        use egui::emath::Numeric;

        let count = columns.len().max(1);
        if columns.iter().all(|column| column.weight.is_none()) {
            return Self::Equal(width / viewport::points(count, 1.0));
        }

        let weight = |column: &Column<'_>| f64::from(column.weight.unwrap_or(1.0));
        let content = width - viewport::points(count, gap);
        let unit = unit_width(
            columns.iter().map(weight),
            f64::from(content),
            f64::from(minimum),
        );
        let mut start = 0.0;
        let mut cells = Vec::with_capacity(count);
        for column in columns {
            let end = start + (weight(column) * unit).max(f64::from(minimum));
            cells.push(Rangef::new(f32::from_f64(start), f32::from_f64(end)));
            start = end + f64::from(gap);
        }
        Self::Weighted(cells)
    }

    pub(super) fn cell(&self, index: usize, gap: f32) -> Rangef {
        match self {
            Self::Equal(stride) => {
                let left = viewport::points(index, *stride);
                Rangef::new(left, left + stride - gap)
            }
            Self::Weighted(cells) => cells
                .get(index)
                .copied()
                .unwrap_or_else(|| Rangef::point(0.0)),
        }
    }
}

fn unit_width(weights: impl Iterator<Item = f64>, mut remaining: f64, minimum: f64) -> f64 {
    let mut sorted: Vec<_> = weights.collect();
    sorted.sort_unstable_by(f64::total_cmp);
    let mut sum = sorted.iter().sum::<f64>();
    // Freeze narrow columns at the hit minimum before dividing the remainder.
    for weight in sorted {
        let unit = remaining / sum;
        if weight * unit >= minimum {
            return unit;
        }
        remaining -= minimum;
        sum -= weight;
    }
    0.0
}
