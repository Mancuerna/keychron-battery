// The executable uses the logo. The tray uses the live value on a 16-unit grid.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub enum Face {
    Logo,
    Waiting,
    Level(u8, bool),
}

fn rounded(x: f32, y: f32, w: f32, h: f32, radius: f32) -> bool {
    let dx = ((x - w / 2.).abs() - w / 2. + radius).max(0.);
    let dy = ((y - h / 2.).abs() - h / 2. + radius).max(0.);
    dx * dx + dy * dy <= radius * radius
}

// Custom 6 × 9 numerals keep the strokes aligned at 16 px without a system font.
fn digit(n: u8, x: f32, y: f32) -> bool {
    if !(0.0..6.).contains(&x) || !(0.0..9.).contains(&y) {
        return false;
    }
    let ring = |top: f32, h: f32| {
        rounded(x, y - top, 6., h, 2.45) && !rounded(x - 1.8, y - top - 1.6, 2.4, h - 3.2, 1.)
    };
    match n {
        0 => ring(0., 9.),
        1 => {
            (2.35..4.3).contains(&x)
                || ((0.5..2.4).contains(&x) && (0.0..2.0).contains(&(y + (x - 2.4) * 0.63)))
        }
        2 => {
            (y <= 3. && ring(0., 5.8))
                || ((2.8..7.6).contains(&y) && (0.0..2.5).contains(&(x + (y - 7.25) * 0.99)))
                || y >= 7.25
        }
        3 => {
            (ring(0., 5.25) && (x >= 1.6 || y < 2.5)) || (ring(3.65, 5.35) && (x >= 1.6 || y > 6.4))
        }
        4 => {
            (3.4..5.2).contains(&x)
                || (5.3..7.).contains(&y)
                || (y < 5.5 && (3.15..5.15).contains(&(x + y * 0.61)))
        }
        5 => {
            (y < 1.7 && x < 5.7)
                || (x < 1.9 && y <= 4.65)
                || (ring(3., 6.) && (x >= 1.7 || y > 6.3 || y <= 4.65))
        }
        6 => ring(3., 6.) || (ring(0., 9.) && (y < 2.45 || x < 2.0)),
        7 => y < 1.75 || (4.6..6.65).contains(&(x + (y - 0.8) * 0.47)),
        8 => ring(0., 5.25) || ring(3.65, 5.35),
        9 => digit(6, 6. - x, 9. - y),
        _ => false,
    }
}

fn number(level: u8, x: f32, y: f32) -> bool {
    let y = y - 4.;
    match level {
        0..=9 => digit(level, x - 5., y),
        100 => {
            digit(1, (x - 0.5) * 1.25, y)
                || digit(0, (x - 5.) * 1.35, y)
                || digit(0, (x - 10.5) * 1.35, y)
        }
        _ => digit(level / 10, x - 1., y) || digit(level % 10, x - 9., y),
    }
}

fn pixel(x: f32, y: f32, face: Face) -> Option<[u8; 3]> {
    let ink = [9, 23, 33];
    let color: [u8; 3] = match face {
        Face::Waiting => [182, 195, 207],
        Face::Level(_, true) => [102, 205, 255],
        Face::Level(0..=10, _) => [255, 108, 108],
        Face::Level(11..=25, _) => [255, 195, 71],
        _ => [75, 235, 171],
    };
    if rounded(x - 5., y, 6., 1.45, 0.7) {
        return Some(color);
    }
    if !rounded(x, y - 2., 16., 14., 3.) {
        return None;
    }
    let marked = match face {
        Face::Waiting => rounded(x - 5., y - 8., 6., 2., 1.),
        Face::Logo => {
            ((3.5..9.8).contains(&y) && x >= 9. - (y - 3.5) * 0.82 && x <= 10. - (y - 3.5) * 0.24)
                || ((8.2..14.5).contains(&y)
                    && x >= 7.5 - (y - 8.2) * 0.24
                    && x <= 12.2 - (y - 8.2) * 0.82)
        }
        Face::Level(level, _) => {
            if rounded(x - 2., y - 14., 12., 1., 0.5) {
                if x < 2. + 12. * f32::from(level) / 100. {
                    return Some(ink);
                }
                return Some(color.map(|c| (u16::from(c) * 3 / 4) as u8));
            }
            number(level, x, y)
        }
    };
    Some(if marked { ink } else { color })
}

// RT_ICON data: BITMAPINFOHEADER, bottom-up BGRA pixels, padded 1-bit AND mask.
pub fn dib(size: u32, face: Face) -> Vec<u8> {
    let mut bytes = Vec::new();
    for field in [
        40,
        size,
        size * 2,
        0x0020_0001,
        0,
        size * size * 4,
        0,
        0,
        0,
        0,
    ] {
        bytes.extend(field.to_le_bytes());
    }
    for y in (0..size).rev() {
        for x in 0..size {
            let mut rgb = [0u32; 3];
            let mut count = 0;
            for dy in 0..4 {
                for dx in 0..4 {
                    let coord = |v, d| ((v * 4 + d) as f32 + 0.5) * 4. / size as f32;
                    if let Some(c) = pixel(coord(x, dx), coord(y, dy), face) {
                        for i in 0..3 {
                            rgb[i] += u32::from(c[i]);
                        }
                        count += 1;
                    }
                }
            }
            for channel in rgb.into_iter().rev() {
                bytes.push((channel / count.max(1)) as u8);
            }
            bytes.push(((count * 255 + 8) / 16) as u8);
        }
    }
    bytes.resize(bytes.len() + (size.div_ceil(32) * 4 * size) as usize, 0);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_levels_are_distinct_even_without_the_bar() {
        let mut seen = HashSet::new();
        for level in 0..=100 {
            let frame = dib(16, Face::Level(level, false));
            // The DIB is stored bottom up. Compare the nine rows of digits only.
            let glyphs = frame[40 + 3 * 64..40 + 12 * 64]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| p[1] < 100)
                .collect::<Vec<_>>();
            assert!(seen.insert(glyphs), "duplicate glyphs at {level}");
        }
    }

    #[test]
    fn charging_and_missing_are_distinct() {
        for size in [16, 20, 24, 32, 48] {
            let full = dib(size, Face::Level(100, false));
            assert_eq!(
                full.len(),
                (40 + size * size * 4 + size.div_ceil(32) * 4 * size) as usize
            );
            assert_ne!(full, dib(size, Face::Level(100, true)));
            assert_ne!(dib(size, Face::Waiting), dib(size, Face::Level(0, false)));
        }
    }
}
