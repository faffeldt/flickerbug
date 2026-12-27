//! Where the LEDs are, in the order of the data line.

use crate::animation::{Animation, Strip};

const MAX_SIDE: usize = 4096;
const MAX_LEDS: usize = 1 << 20;
const DOT: f32 = 0.75;

pub struct Layout {
    pub width: usize,
    pub height: usize,
    pub leds: usize,
    /// Only for strips. Without them the LEDs are a full panel, row by row from the top left.
    pub positions: Option<Vec<[f32; 2]>>,
    /// The size to draw an LED at, small enough that dense strips still show single LEDs.
    pub dot: f32,
}

impl Layout {
    pub fn new(animation: &Animation) -> Result<Self, String> {
        let &Animation { width, height, .. } = animation;
        if ![width, height]
            .iter()
            .all(|side| (1..=MAX_SIDE).contains(side))
        {
            return Err(format!("width and height must be between 1 and {MAX_SIDE}"));
        }
        let leds = if animation.strips.is_empty() {
            width * height
        } else {
            animation
                .strips
                .iter()
                .fold(0, |sum: usize, strip| sum.saturating_add(strip.leds))
        };
        if leds > MAX_LEDS {
            return Err(format!(
                "an animation can have up to {MAX_LEDS} LEDs, not {leds}"
            ));
        }
        if animation.strips.is_empty() {
            return Ok(Self {
                width,
                height,
                leds,
                positions: None,
                dot: DOT,
            });
        }

        let mut positions = Vec::with_capacity(leds);
        let mut spacing = 1.0_f32;
        for (i, strip) in animation.strips.iter().enumerate() {
            let step = place(strip, width, height, &mut positions)
                .map_err(|e| format!("strip {i}: {e}"))?;
            spacing = spacing.min(step);
        }
        Ok(Self {
            width,
            height,
            leds,
            positions: Some(positions),
            dot: DOT * spacing,
        })
    }

    pub fn position(&self, led: usize) -> [f32; 2] {
        match &self.positions {
            Some(positions) => positions[led],
            None => [(led % self.width) as f32, (led / self.width) as f32],
        }
    }
}

/// Spreads the LEDs evenly along the path and returns the distance between two of them.
fn place(
    strip: &Strip,
    width: usize,
    height: usize,
    positions: &mut Vec<[f32; 2]>,
) -> Result<f32, String> {
    let (right, bottom) = ((width - 1) as f32, (height - 1) as f32);
    let is_inside = |&[x, y]: &[f32; 2]| (0.0..=right).contains(&x) && (0.0..=bottom).contains(&y);
    if let Some([x, y]) = strip.path.iter().find(|point| !is_inside(point)) {
        return Err(format!(
            "the point [{x:?}, {y:?}] is outside of [0.0, 0.0] to [{right:?}, {bottom:?}]"
        ));
    }
    if strip.leds == 0 {
        return Err("needs at least one LED".into());
    }
    let first = *strip.path.first().ok_or("path needs at least one point")?;
    positions.push(first);
    if strip.leds == 1 {
        return Ok(1.0);
    }

    let lines: Vec<_> = strip
        .path
        .windows(2)
        .map(|ends| {
            let (from, to) = (ends[0], ends[1]);
            (from, to, (to[0] - from[0]).hypot(to[1] - from[1]))
        })
        .filter(|(.., length)| *length > 0.0)
        .collect();
    let Some(&(_, last, _)) = lines.last() else {
        return Err("more than one LED needs a path with two different points".into());
    };
    let step = lines.iter().map(|(.., length)| length).sum::<f32>() / (strip.leds - 1) as f32;
    let mut line = 0;
    let mut line_start = 0.0;
    for led in 1..strip.leds - 1 {
        let along = led as f32 * step;
        while line < lines.len() - 1 && along > line_start + lines[line].2 {
            line_start += lines[line].2;
            line += 1;
        }
        let (from, to, length) = lines[line];
        let amount = ((along - line_start) / length).min(1.0);
        positions.push([0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * amount));
    }
    positions.push(last);
    Ok(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(strips: &str) -> Result<Layout, String> {
        let text =
            format!("width = 5\nheight = 3\nduration_ms = 100\ncode = \"\"\nstrips = {strips}");
        Layout::new(&Animation::from_toml(&text)?)
    }

    #[test]
    fn strips_follow_their_path_one_after_the_other() {
        let layout = layout(
            "[{ leds = 4, path = [[0, 0], [4, 0], [4, 2]] }, { leds = 1, path = [[1, 2.5]] }]",
        );
        assert_eq!(
            layout.err(),
            Some("strip 1: the point [1.0, 2.5] is outside of [0.0, 0.0] to [4.0, 2.0]".into())
        );

        let layout = self::layout(
            "[{ leds = 4, path = [[0, 0], [4, 0], [4, 2]] }, { leds = 1, path = [[1, 1.5]] }]",
        )
        .unwrap();
        assert_eq!(layout.leds, 5);
        assert_eq!(
            layout.positions.unwrap(),
            [[0.0, 0.0], [2.0, 0.0], [4.0, 0.0], [4.0, 2.0], [1.0, 1.5]]
        );
    }

    #[test]
    fn strips_that_cannot_be_placed_are_refused() {
        for strips in [
            "[{ leds = 0, path = [[0, 0]] }]",
            "[{ leds = 1, path = [] }]",
            "[{ leds = 2, path = [[1, 1], [1, 1]] }]",
            "[{ leds = 2, path = [[0, 0], [nan, 1]] }]",
            "[{ leds = 9000000000, path = [[0, 0], [1, 1]] }]",
        ] {
            assert!(layout(strips).is_err(), "{strips}");
        }
    }
}
