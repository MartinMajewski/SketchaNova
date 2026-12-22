//! The size of the full interface (spec 017, FR-017 and FR-018, research R8). It changes only
//! the display. No project file and no export contains it.
use egui::Vec2;

/// The smallest window at a size of 1.0. The layout needs this space in points.
pub(crate) const MIN_WINDOW: Vec2 = Vec2::new(960.0, 600.0);
const SMALLEST: f32 = 0.8;
const LARGEST: f32 = 2.0;
const STEP: f32 = 0.1;

fn round(size: f32) -> f32 {
    (size / STEP).round() * STEP
}

/// A size from the preferences. A missing or non-finite value gives the standard size.
pub(crate) fn from_saved(saved: Option<f32>) -> f32 {
    saved
        .filter(|s| s.is_finite())
        .map_or(1.0, |s| round(s.clamp(SMALLEST, LARGEST)))
}

/// The largest step that keeps the layout in a window of `window` points at size 1.0.
fn largest_fit(window: Vec2) -> f32 {
    let ratio = (window / MIN_WINDOW).min_elem();
    // A window has full pixels, thus its size can be a small part less than the exact step.
    let steps = (ratio / STEP + 0.05).floor();
    (steps * STEP).clamp(SMALLEST, LARGEST)
}

/// The size that the window shows. The selected size stays, and returns in a larger window.
pub(crate) fn used(selected: f32, window: Vec2) -> f32 {
    selected.min(largest_fit(window))
}

/// The next larger size, or why there is none.
pub(crate) fn larger(selected: f32, window: Vec2) -> Result<f32, &'static str> {
    let next = round(used(selected, window) + STEP);
    if next > LARGEST + STEP / 2.0 {
        Err("This is the largest size")
    } else if next > largest_fit(window) + STEP / 2.0 {
        Err("The window is too small for a larger size")
    } else {
        Ok(next)
    }
}

/// The next smaller size, or why there is none.
pub(crate) fn smaller(selected: f32, window: Vec2) -> Result<f32, &'static str> {
    let next = round(used(selected, window) - STEP);
    if next < SMALLEST - STEP / 2.0 {
        Err("This is the smallest size")
    } else {
        Ok(next)
    }
}

/// The standard size, or why it is not available.
pub(crate) fn standard(selected: f32) -> Result<f32, &'static str> {
    if (selected - 1.0).abs() < STEP / 2.0 {
        Err("This is the standard size")
    } else {
        Ok(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIG: Vec2 = Vec2::new(4000.0, 3000.0);

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn a_saved_size_is_always_valid() {
        for (saved, expected) in [
            (None, 1.0),
            (Some(f32::NAN), 1.0),
            (Some(f32::INFINITY), 1.0),
            (Some(-3.0), 0.8),
            (Some(99.0), 2.0),
            (Some(1.26), 1.3),
        ] {
            assert!(near(from_saved(saved), expected), "{saved:?}");
        }
    }

    #[test]
    fn the_steps_go_from_80_to_200_percent() {
        let mut size = 0.8;
        let mut steps = 0;
        while let Ok(next) = larger(size, BIG) {
            assert!(near(smaller(next, BIG).unwrap(), size));
            size = next;
            steps += 1;
        }
        assert_eq!(steps, 12);
        assert!(near(size, 2.0));
        assert!(smaller(0.8, BIG).is_err());
        assert!(standard(1.0).is_err());
        assert!(near(standard(1.5).unwrap(), 1.0));
    }

    #[test]
    fn a_small_window_limits_the_size_and_a_large_window_returns_it() {
        for (window, expected) in [
            (MIN_WINDOW, 1.0),
            (Vec2::new(1055.9, 660.0), 1.1),
            (Vec2::new(1440.0, 900.0), 1.5),
            (Vec2::new(4000.0, 700.0), 1.1),
            (BIG, 1.8),
        ] {
            assert!(near(used(1.8, window), expected), "{window:?}");
        }
        assert!(larger(1.0, MIN_WINDOW).is_err());
        // From a limited size, the next smaller size is smaller than the visible size.
        assert!(near(smaller(1.8, MIN_WINDOW).unwrap(), 0.9));
    }
}
