#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }

    pub fn from_hex(hex: &str) -> Option<Rgb> {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Rgb { r, g, b })
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    fn to_hsl(self) -> (f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if (max - min).abs() < f64::EPSILON {
            return (0.0, 0.0, l);
        }
        let delta = max - min;
        let s = if l > 0.5 {
            delta / (2.0 - max - min)
        } else {
            delta / (max + min)
        };
        let h = if (max - r).abs() < f64::EPSILON {
            (g - b) / delta + (if g < b { 6.0 } else { 0.0 })
        } else if (max - g).abs() < f64::EPSILON {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        (h * 60.0, s, l)
    }

    fn from_hsl(h: f64, s: f64, l: f64) -> Rgb {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = (h % 360.0 + 360.0) % 360.0 / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r1, g1, b1) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Rgb {
            r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }
}

/// The ten palette steps antd derives from a seed color. `5` is the base
/// step, `6` is the primary color step used by components.
pub fn generate_palette(seed: Rgb) -> [Rgb; 10] {
    let (h, s, l) = seed.to_hsl();
    let light_steps = [4.7, 3.9, 3.1, 2.3, 1.5];
    let dark_steps = [1.05, 0.9, 0.75, 0.6, 0.45];
    let mut palette = [Rgb::new(0, 0, 0); 10];
    for (index, factor) in light_steps.iter().enumerate() {
        palette[index] = Rgb::from_hsl(h, s.clamp(0.0, 0.9), (l / factor).clamp(0.0, 1.0));
    }
    palette[5] = seed;
    for (index, factor) in dark_steps.iter().enumerate() {
        let base = l * factor;
        palette[6 + index] = Rgb::from_hsl(h, s.clamp(0.0, 0.92), base.clamp(0.0, 1.0));
    }
    palette
}

/// The hex string of palette step `index` (1..=10).
pub fn palette_hex(seed: Rgb, index: usize) -> String {
    let palette = generate_palette(seed);
    palette[(index - 1).min(9)].to_hex()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let color = Rgb::from_hex("#1677ff").unwrap();
        assert_eq!(color, Rgb::new(0x16, 0x77, 0xff));
        assert_eq!(color.to_hex(), "#1677ff");
        assert!(Rgb::from_hex("#12").is_none());
        assert!(Rgb::from_hex("zzzzzz").is_none());
    }

    #[test]
    fn palette_seed_is_step_six() {
        let seed = Rgb::from_hex("#1677ff").unwrap();
        let palette = generate_palette(seed);
        assert_eq!(palette[5], seed);
        assert_eq!(palette_hex(seed, 6), "#1677ff");
    }

    #[test]
    fn palette_steps_lighten_then_darken() {
        let seed = Rgb::from_hex("#1677ff").unwrap();
        let palette = generate_palette(seed);
        let (.., l1) = palette[0].to_hsl();
        let (.., l4) = palette[3].to_hsl();
        let (.., l6) = palette[5].to_hsl();
        let (.., l9) = palette[8].to_hsl();
        assert!(l1 > l4);
        assert!(l4 > l6);
        assert!(l6 > l9);
    }

    #[test]
    fn palette_is_deterministic() {
        let seed = Rgb::from_hex("#722ed1").unwrap();
        assert_eq!(generate_palette(seed), generate_palette(seed));
    }
}
