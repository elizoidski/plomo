//! Models are made in Blender (see art/) and arrive in the page as packs. This side only knows their names and sizes.
pub use crate::names::*;

/// Colour from a hex value, decoded to linear light.
pub const fn col(h: u32) -> [f32; 3] {
    let r = ((h >> 16) & 255) as f32 / 255.0;
    let g = ((h >> 8) & 255) as f32 / 255.0;
    let b = (h & 255) as f32 / 255.0;
    [r * r, g * g, b * b]
}
