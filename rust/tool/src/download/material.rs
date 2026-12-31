// pxl-tool/download/material.rs

//! The materials' images (`spec/spec/asset/material.json5`): fetches each source from ambientCG,
//! kept under `asset/raw/material/`, and lays its tile into the two images that ship,
//! `asset/content/material/`. Follow with `make ingest-asset`.
//!
//!   make download-material

use std::path::Path;
use std::process::Command;

use image::imageops::{self, FilterType};
use image::{Rgb, RgbImage};

use crate::color::{linear, srgb};
use crate::spec::asset::Materials;
use crate::{fetch, root, spec};

const QUALITY: f32 = 92.0;

/// The image of `zip` whose name ends in `map`.
fn map_of(zip: &Path, map: &str) -> Result<Option<RgbImage>, String> {
    let out = Command::new("unzip")
        .args(["-p", &zip.to_string_lossy(), &format!("*_{map}.jpg")])
        .output()
        .map_err(|e| format!("unzip: {e}"))?;
    if out.stdout.is_empty() {
        return Ok(None);
    }
    image::load_from_memory(&out.stdout)
        .map(|i| Some(i.to_rgb8()))
        .map_err(|e| format!("{} {map}: {e}", zip.display()))
}

/// `img` as a tile: scaled to `size` across, and repeated down where it is wider than high.
fn tile(img: &RgbImage, size: u32) -> RgbImage {
    let height = size * img.height() / img.width();
    let scaled = imageops::resize(img, size, height, FilterType::Lanczos3);
    RgbImage::from_fn(size, size, |x, y| *scaled.get_pixel(x, y % height))
}

/// The tile `color`, darkened by its occlusion `ao`, over its own mean in linear light, as a
/// share of `range`.
fn over_mean(color: &RgbImage, ao: Option<&RgbImage>, range: f64) -> RgbImage {
    let lit = |x: u32, y: u32| {
        let open = ao.map_or(1.0, |a| f64::from(a.get_pixel(x, y).0[0]) / 255.0);
        color.get_pixel(x, y).0.map(|c| linear(c) * open)
    };
    let mut sum = [0.0f64; 3];
    for (x, y, _) in color.enumerate_pixels() {
        let c = lit(x, y);
        (0..3).for_each(|k| sum[k] += c[k]);
    }
    let texel_cnt = f64::from(color.width() * color.height());
    let mean = sum.map(|s| (s / texel_cnt).max(1e-4));
    RgbImage::from_fn(color.width(), color.height(), |x, y| {
        let c = lit(x, y);
        Rgb(core::array::from_fn(|k| {
            srgb((c[k] / mean[k] / range).min(1.0))
        }))
    })
}

fn write(path: &Path, img: &RgbImage) -> Result<(), String> {
    let bytes = webp::Encoder::from_rgb(img.as_raw(), img.width(), img.height()).encode(QUALITY);
    std::fs::create_dir_all(path.parent().ok_or("no parent")?).map_err(|e| e.to_string())?;
    std::fs::write(path, &*bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("[material] {} {} KiB", path.display(), bytes.len() / 1024);
    Ok(())
}

pub fn run() -> Result<(), String> {
    let Materials {
        color,
        surface,
        tile_size,
        column_cnt,
        color_range,
        sources,
    } = spec::asset::materials()?;
    let root = root();
    let rows = (sources.len() as u32).div_ceil(column_cnt);
    let sheet = || RgbImage::new(column_cnt * tile_size, rows * tile_size);
    let (mut colors, mut surfaces) = (sheet(), sheet());
    for (n, id) in sources.iter().enumerate() {
        let zip = root.join(format!("asset/raw/material/{id}.zip"));
        if !zip.exists() {
            let bytes = fetch::get(&format!("https://ambientcg.com/get?file={id}_1K-JPG.zip"))?;
            std::fs::create_dir_all(zip.parent().ok_or("no parent")?).map_err(|e| e.to_string())?;
            std::fs::write(&zip, bytes).map_err(|e| format!("{}: {e}", zip.display()))?;
        }
        let map = |name: &str| Ok::<_, String>(map_of(&zip, name)?.map(|i| tile(&i, tile_size)));
        let need = |name: &str| map(name)?.ok_or(format!("{id} has no {name}"));
        let (normal, roughness) = (need("NormalGL")?, need("Roughness")?);
        let tiles = [
            over_mean(
                &need("Color")?,
                map("AmbientOcclusion")?.as_ref(),
                color_range,
            ),
            RgbImage::from_fn(tile_size, tile_size, |x, y| {
                let [nx, ny, _] = normal.get_pixel(x, y).0;
                Rgb([nx, ny, roughness.get_pixel(x, y).0[0]])
            }),
        ];
        let at = [n as u32 % column_cnt, n as u32 / column_cnt].map(|k| i64::from(k * tile_size));
        imageops::replace(&mut colors, &tiles[0], at[0], at[1]);
        imageops::replace(&mut surfaces, &tiles[1], at[0], at[1]);
    }
    let content = root.join("asset/content");
    write(&content.join(color), &colors)?;
    write(&content.join(surface), &surfaces)
}
