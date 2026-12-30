use flieder_design::Capabilities;

/// Independent pointer capabilities reported by the browser.
#[derive(Clone, Copy)]
pub(super) struct Pointers {
    pub(super) fine: bool,
    pub(super) coarse: bool,
}

impl Pointers {
    pub(super) const fn capabilities(self, touch_points: i32, direct: bool) -> Capabilities {
        match (self.fine, direct || (self.coarse && touch_points > 0)) {
            (true, true) => Capabilities::Hybrid,
            (true, false) => Capabilities::Precise,
            (false, true) => Capabilities::Touch,
            (false, false) => Capabilities::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use flieder_design::{Capabilities, Density, DensityPreference};

    use super::Pointers;

    #[test]
    fn reports_need_both_indicators_unless_contact_is_confirmed() {
        for fine in [false, true] {
            for coarse in [false, true] {
                for count in [-1, 0, 1, 5] {
                    let devices = Pointers { fine, coarse };
                    let report = devices.capabilities(count, false);
                    let direct = devices.capabilities(count, true);
                    assert_eq!(report.has_touch(), coarse && count > 0, "points: {count}");
                    assert!(direct.has_touch(), "a direct touch confirms availability");
                    assert_eq!(direct == Capabilities::Hybrid, fine, "hybrid input");
                    let size = DensityPreference::Touch.resolve(report, Density::Comfortable);
                    assert_eq!(size == Density::Touch, report.has_touch(), "saved touch");
                }
            }
        }
    }
}
