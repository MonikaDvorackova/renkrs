use crate::{Color, ColorChannel, Rgb};

/// CIE XYZ coordinates using the D65 white point and a 2-degree observer.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Xyz {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Xyz {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

impl Color<f32> for Xyz {
    fn as_slice(&self) -> &[f32] {
        // SAFETY: repr(C) contains exactly three f32 fields.
        unsafe { std::slice::from_raw_parts((self as *const Self).cast::<f32>(), 3) }
    }
}

fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb(v: f32) -> f32 {
    let v = if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    v.clamp(0.0, 1.0)
}

impl<T: ColorChannel> From<Rgb<T>> for Xyz {
    fn from(rgb: Rgb<T>) -> Self {
        let r = linear(rgb.r.convert());
        let g = linear(rgb.g.convert());
        let b = linear(rgb.b.convert());
        Self::new(
            0.4124564 * r + 0.3575761 * g + 0.1804375 * b,
            0.2126729 * r + 0.7151522 * g + 0.0721750 * b,
            0.0193339 * r + 0.1191920 * g + 0.9503041 * b,
        )
    }
}

impl<T: ColorChannel> From<Xyz> for Rgb<T> {
    fn from(xyz: Xyz) -> Self {
        Self::new(
            T::from_f32(srgb(
                3.2404542 * xyz.x - 1.5371385 * xyz.y - 0.4985314 * xyz.z,
            )),
            T::from_f32(srgb(
                -0.9692660 * xyz.x + 1.8760108 * xyz.y + 0.0415560 * xyz.z,
            )),
            T::from_f32(srgb(
                0.0556434 * xyz.x - 0.2040259 * xyz.y + 1.0572252 * xyz.z,
            )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d65_red_and_round_trip() {
        let red = Xyz::from(Rgb::new(255_u8, 0, 0));
        assert!((red.x - 0.4124564).abs() < 0.00001);
        assert!((red.y - 0.2126729).abs() < 0.00001);
        assert!((red.z - 0.0193339).abs() < 0.00001);
        for rgb in [
            Rgb::new(0_u8, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(42, 137, 219),
        ] {
            let restored: Rgb<u8> = Xyz::from(rgb).into();
            assert_eq!(rgb, restored);
        }
    }
}
