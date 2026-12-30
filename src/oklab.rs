use crate::{Color, ColorChannel, Rgb};

/// Oklab color with perceptual lightness and two opponent-color coordinates.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Oklab {
    /// Perceptual lightness, normally in the range 0 to 1.
    pub l: f32,
    /// Green–red opponent coordinate.
    pub a: f32,
    /// Blue–yellow opponent coordinate.
    pub b: f32,
}

impl Oklab {
    pub fn new(l: f32, a: f32, b: f32) -> Self {
        Self { l, a, b }
    }
}

impl Color<f32> for Oklab {
    fn as_slice(&self) -> &[f32] {
        // SAFETY: repr(C) contains exactly three f32 fields.
        unsafe { std::slice::from_raw_parts((self as *const Self).cast::<f32>(), 3) }
    }
}

fn linearize(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn encode(v: f32) -> f32 {
    if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

impl<T: ColorChannel> From<Rgb<T>> for Oklab {
    fn from(rgb: Rgb<T>) -> Self {
        let r = linearize(rgb.r.convert());
        let g = linearize(rgb.g.convert());
        let b = linearize(rgb.b.convert());
        let l = (0.41222146 * r + 0.53633255 * g + 0.051445995 * b).cbrt();
        let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
        let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
        Self::new(
            0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
            1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
            0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
        )
    }
}

impl<T: ColorChannel> From<Oklab> for Rgb<T> {
    fn from(lab: Oklab) -> Self {
        let l = (lab.l + 0.39633778 * lab.a + 0.21580376 * lab.b).powi(3);
        let m = (lab.l - 0.10556135 * lab.a - 0.06385417 * lab.b).powi(3);
        let s = (lab.l - 0.08948418 * lab.a - 1.2914855 * lab.b).powi(3);
        Self::new(
            T::from_f32(encode(4.0767417 * l - 3.3077116 * m + 0.23096994 * s).clamp(0.0, 1.0)),
            T::from_f32(encode(-1.268438 * l + 2.6097574 * m - 0.34131938 * s).clamp(0.0, 1.0)),
            T::from_f32(encode(-0.0041960863 * l - 0.7034186 * m + 1.7076147 * s).clamp(0.0, 1.0)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_matches_oklab_reference() {
        let red = Oklab::from(Rgb::new(1.0_f32, 0.0, 0.0));
        assert!((red.l - 0.627955).abs() < 0.00001);
        assert!((red.a - 0.224863).abs() < 0.00001);
        assert!((red.b - 0.125846).abs() < 0.00001);
    }

    #[test]
    fn rgb_round_trips() {
        for rgb in [
            Rgb::new(0_u8, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(43, 128, 231),
        ] {
            let restored: Rgb<u8> = Oklab::from(rgb).into();
            assert_eq!(rgb, restored);
        }
    }
}
