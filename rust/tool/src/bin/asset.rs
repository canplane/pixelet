// pxl-tool/bin/asset.rs

//! Every shipped file, `asset/content/`, into the bucket's form, named by the
//! SHA-256 of its bytes alone: served with a year's `max-age` and no purge, a
//! changed file gets a new name, and where a file lies names nothing. What a
//! catalog calls it, its path under `asset/content/`, is the table's to map.
//!
//!   make ingest-asset

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sha2::{Digest, Sha256};
use xpute_gen::fmt::format_text;

use pxl_tool::asset::table::Row;
use pxl_tool::asset::{glb, symbol, table};
use pxl_tool::root;
use pxl_tool::spec;

/// Mirrored by the Worker's `KEY_RE` and the UI's `asset_url`.
const KEY_PREFIX: &str = "asset/";

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, base, out)?;
            continue;
        }
        let rel = path
            .strip_prefix(base)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        if rel.ends_with(".glb") || rel.ends_with(".png") || rel.ends_with(".webp") {
            out.push((rel, path));
        }
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes' name in the bucket: their hash, and the extension their type is read by.
fn bucket_name(rel: &str, bytes: &[u8]) -> String {
    let ext = rel.rsplit_once('.').map_or("", |(_, ext)| ext);
    format!("{}.{ext}", hex(bytes))
}

fn write_formatted(path: &Path, text: &str) -> Result<(), String> {
    let text = format_text(&path.to_string_lossy(), text.to_string())?;
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[ingest] {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let root = root();
    let (raw_dir, asset_dir) = (root.join("asset/raw"), root.join("asset/content"));
    let out_dir = root.join("out/asset");

    let mut files = Vec::new();
    walk(&asset_dir, &asset_dir, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut rows: Vec<Row> = Vec::with_capacity(files.len());
    let mut total: u64 = 0;
    for (rel, path) in &files {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let is_model = rel.ends_with(".glb");
        let name = bucket_name(rel, &bytes);
        let extent = if is_model {
            Some(glb::extent(&bytes).map_err(|e| format!("{rel}: {e}"))?)
        } else {
            None
        };

        std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
        std::fs::write(out_dir.join(&name), &bytes).map_err(|e| e.to_string())?;

        total += bytes.len() as u64;
        rows.push(Row {
            path: rel.clone(),
            key: format!("{KEY_PREFIX}{name}"),
            bytes: u32::try_from(bytes.len())
                .map_err(|_| format!("{rel}: more bytes than a u32 counts"))?,
            extent,
        });
    }

    // The place symbols, which the client draws from its own binary rather than fetches.
    let symbols = symbol::symbols(&raw_dir.join("place/symbol"))?;
    let masks: Vec<u8> = symbols
        .iter()
        .flat_map(|s| s.mask.iter().copied())
        .collect();
    std::fs::write(root.join("rust/spec/src/asset/symbol.mask"), &masks)
        .map_err(|e| e.to_string())?;
    for o in symbol::outputs(&root, &symbols)? {
        write_formatted(&root.join(&o.path), &o.text)?;
    }

    // What the code is generated from: the host's table and the
    // catalog.
    write_formatted(
        &root.join("spec/spec/asset/ingest.json5"),
        &table::render_json(
            &rows,
            &symbols
                .iter()
                .map(|s| s.file_name.clone())
                .collect::<Vec<_>>(),
        ),
    )?;
    spec::generate(true)?;

    println!(
        "[ingest] {} assets, {:.1} MiB -> out/asset/, spec/spec/asset/ingest.json5 and what it generates written",
        rows.len(),
        total as f64 / 1024.0 / 1024.0
    );
    Ok(())
}
