// pxl-render/paint/ground.rs

//! How an asset that fills a cell is drawn, by its value alone: its color and its material as
//! the catalog gives them (object.rs). A ground look and a placed cube of that look share one
//! entry.

use pxl_spec::asset::color;
use pxl_spec::asset::cube::Sentinel;
use pxl_spec::color::linear;
use xpute_kit::status::bug::OrBug;
use xpute_kit::status::errno::Errno;

use crate::paint::object::PAINTER;

/// The number of values a ground's byte can take. Every value below it is one of them.
const BYTES: usize = u8::MAX as usize + 1;

/// Each value's look as a ray's pixel paints it (frame/shader/screen_ray.wgsl `look`). The look
/// depends on the value alone, whichever source holds it. It is two words, its color in linear
/// light, which a pixel is lit in: its red and green; then its blue, with its material above
/// it. Each channel is 16 bits of the unit (WGSL `unpack2x16unorm`), which keeps dark colors
/// free of bands. A value with no look, such as the bedrock's `unknown` or a byte no look
/// names, is drawn as `unknown`.
pub fn look_words() -> Vec<[u32; 2]> {
    let unknown = color::sentinel(Sentinel::Unknown as u16).or_bug(Errno::ENOTRECOVERABLE);
    let unit = |v: u32| (linear(v as u8) * f64::from(u16::MAX)).round_ties_even() as u32;
    (0..PAINTER.state_cnt().max(BYTES))
        .map(|v| PAINTER.look_of(v as u32).unwrap_or(unknown))
        .map(|s| {
            [
                unit(s.rgb >> 16) | unit(s.rgb >> 8) << 16,
                unit(s.rgb) | u32::from(s.material as u8) << 16,
            ]
        })
        .collect()
}
