//! Scissors cut to the area every attachment of a fitted pass covers.

use alloc::vec::Vec;
use wcontainers_gpu::draw::ScissorRect;

/// Cuts `scissors` to `area` (from [`wcontainers_gpu::passes::PassTracker::before_draw`]), or gives `area`
/// itself for a draw without scissors.
pub fn cut_scissors(scissors: &[ScissorRect], area: ScissorRect, out: &mut Vec<ScissorRect>) {
    out.clear();
    if scissors.is_empty() {
        out.push(area);
        return;
    }
    for s in scissors {
        let x = s.x.max(area.x);
        let y = s.y.max(area.y);
        let right = s.x.saturating_add(s.width).min(area.x + area.width).max(x);
        let bottom =
            s.y.saturating_add(s.height)
                .min(area.y + area.height)
                .max(y);
        out.push(ScissorRect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scissors_reaching_past_the_largest_offset_are_cut_to_the_area() {
        let area = ScissorRect {
            x: 0,
            y: 0,
            width: 4,
            height: 4,
        };
        let wide = ScissorRect {
            x: 1,
            y: 1,
            width: u32::MAX,
            height: u32::MAX,
        };
        let mut out = Vec::new();
        cut_scissors(&[wide], area, &mut out);
        assert_eq!(
            out,
            [ScissorRect {
                x: 1,
                y: 1,
                width: 3,
                height: 3
            }]
        );
    }

    /// Each scissor is cut to its part inside the area, one apart from it to nothing beside it, and what the list held
    /// before is gone; a draw without scissors has the area's own.
    #[test]
    fn each_scissor_is_cut_to_its_part_inside_the_area() {
        let rect = |[x, y, width, height]: [u32; 4]| ScissorRect {
            x,
            y,
            width,
            height,
        };
        let area = rect([10, 20, 30, 40]);
        let mut out = Vec::from([rect([1, 2, 3, 4])]);
        cut_scissors(&[], area, &mut out);
        assert_eq!(out, [area]);
        let cases = [
            // Inside; over each corner; past each side.
            ([12, 25, 5, 7], [12, 25, 5, 7]),
            ([4, 5, 10, 20], [10, 20, 4, 5]),
            ([35, 50, 10, 20], [35, 50, 5, 10]),
            ([0, 30, 5, 5], [10, 30, 0, 5]),
            ([50, 30, 5, 5], [50, 30, 0, 5]),
            ([15, 3, 5, 5], [15, 20, 5, 0]),
            ([15, 70, 5, 5], [15, 70, 5, 0]),
        ];
        let given = cases.map(|(given, _)| rect(given));
        cut_scissors(&given, area, &mut out);
        assert_eq!(out, cases.map(|(_, want)| rect(want)));
    }
}
