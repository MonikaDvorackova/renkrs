use crate::{Color, ColorChannel, Rgb};

/// Full-range YUV using BT.601 luma coefficients on nonlinear RGB channels.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Yuv {
    /// Luma, normally in the range 0 to 1.
    pub y: f32,
    /// Blue difference, normally in the range -0.436 to 0.436.
    pub u: f32,
    /// Red difference, normally in the range -0.615 to 0.615.
    pub v: f32,
}

impl Yuv {
    pub fn new(y: f32, u: f32, v: f32) -> Self {
        Self { y, u, v }
    }
}

impl Color<f32> for Yuv {
    fn as_slice(&self) -> &[f32] {
        // SAFETY: repr(C) contains exactly three f32 fields.
        unsafe { std::slice::from_raw_parts((self as *const Self).cast::<f32>(), 3) }
    }
}

impl<T: ColorChannel> From<Rgb<T>> for Yuv {
    fn from(rgb: Rgb<T>) -> Self {
        let (r, g, b): (f32, f32, f32) = (rgb.r.convert(), rgb.g.convert(), rgb.b.convert());
        let y = 0.299 * r + 0.587 * g + 0.114 * b;
        Self::new(y, 0.492 * (b - y), 0.877 * (r - y))
    }
}

impl<T: ColorChannel> From<Yuv> for Rgb<T> {
    fn from(yuv: Yuv) -> Self {
        let r = yuv.y + yuv.v / 0.877;
        let b = yuv.y + yuv.u / 0.492;
        let g = (yuv.y - 0.299 * r - 0.114 * b) / 0.587;
        Self::new(
            T::from_f32(r.clamp(0.0, 1.0)),
            T::from_f32(g.clamp(0.0, 1.0)),
            T::from_f32(b.clamp(0.0, 1.0)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_and_round_trip() {
        let red = Yuv::from(Rgb::new(255_u8, 0, 0));
        assert!((red.y - 0.299).abs() < 0.00001);
        assert!((red.u + 0.147108).abs() < 0.00001);
        assert!((red.v - 0.614777).abs() < 0.00001);
        for rgb in [
            Rgb::new(0_u8, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(42, 137, 219),
        ] {
            let restored: Rgb<u8> = Yuv::from(rgb).into();
            assert_eq!(rgb, restored);
        }
    }
}
