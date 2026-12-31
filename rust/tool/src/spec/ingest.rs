// pxl-tool/spec/ingest.rs

//! What the asset ingest wrote (`spec/spec/asset/ingest.json5`), rendered:
//! the files, each by its number with every field on both sides, which binds
//! a file's number to its bucket key. A path is the specs' and the tools' name for a file, and a
//! file name a symbol's; what is generated elsewhere names a file by its
//! number (`file_number`), and a symbol by its own (`symbol_number`).

use std::sync::OnceLock;

use xpute_gen::spec::data::{DataSpec, table_outputs};

use super::{Node, Output, description, marks, read};
use crate::root;

pub(crate) const INGEST_JSON: &str = "spec/spec/asset/ingest.json5";

pub struct File {
    pub path: String,
    /// ENU (x, y, z-up); None for an image.
    pub extent: Option<[f64; 3]>,
}

/// Every file, in the order that numbers it after ASSET from 1.
pub fn files() -> Result<Vec<File>, String> {
    let spec = read(INGEST_JSON)?;
    let rows = spec
        .get("files")
        .map(Node::val)
        .and_then(Node::arr)
        .ok_or(format!("{INGEST_JSON}: no files"))?;
    rows.iter()
        .map(|r| {
            let at = |field: &str| format!("{INGEST_JSON}: a file's {field}");
            let extent = match r.get("extent").map(Node::val).and_then(Node::arr) {
                None => None,
                Some(e) => Some(
                    e.iter()
                        .map(Node::num)
                        .collect::<Option<Vec<_>>>()
                        .and_then(|e| e.try_into().ok())
                        .ok_or(at("extent"))?,
                ),
            };
            Ok(File {
                path: r.str_at("path").ok_or(at("path"))?.to_string(),
                extent,
            })
        })
        .collect()
}

/// `path`'s number after ASSET, from 1.
pub(crate) fn file_number(path: &str) -> Result<u32, String> {
    static PATHS: OnceLock<Result<Vec<String>, String>> = OnceLock::new();
    let paths = PATHS
        .get_or_init(|| Ok(files()?.into_iter().map(|f| f.path).collect()))
        .as_ref()
        .map_err(Clone::clone)?;
    paths
        .iter()
        .position(|p| p == path)
        .map(|i| i as u32 + 1)
        .ok_or(format!(
            "{path} is no file of {INGEST_JSON}: run the asset ingest"
        ))
}

/// The symbol whose file is `name` (as Maki gives it), by its place among
/// those the ingest rasterized, from 1.
pub(crate) fn symbol_number(name: &str) -> Result<u16, String> {
    static NAMES: OnceLock<Result<Vec<String>, String>> = OnceLock::new();
    let names = NAMES
        .get_or_init(|| {
            read(INGEST_JSON)?
                .get("symbols")
                .and_then(Node::arr)
                .and_then(|s| s.iter().map(|p| p.str().map(str::to_string)).collect())
                .ok_or(format!("{INGEST_JSON}: no symbols"))
        })
        .as_ref()
        .map_err(Clone::clone)?;
    names
        .iter()
        .position(|n| n == name)
        .map(|i| i as u16 + 1)
        .ok_or(format!(
            "{name} is no symbol of {INGEST_JSON}: run the asset ingest"
        ))
}

/// The files, written by xpute's generator from the ingest's own `files`:
/// every field of each file on both sides.
pub fn outputs() -> Result<Vec<Output>, String> {
    let spec = read(INGEST_JSON)?;
    let files = spec
        .get("files")
        .filter(|f| f.is_wrapper())
        .ok_or(format!("{INGEST_JSON}: no files"))?;
    let table = Node::Obj(vec![
        (
            "$description".into(),
            description(&[
                "Every shipped asset by its number after ASSET, file n at `ASSET_FILES[n - 1]`",
                "(ts/client/src/service/sys/fs/asset.ts).",
            ]),
        ),
        (
            "ASSET_FILES".into(),
            Node::Obj(vec![
                (
                    "$description".into(),
                    description(&[
                        "Each file: its path below asset/content/, the specs' and the tools' name for it;",
                        "its bucket key, the SHA-256 of its bytes, which where it lies does not change;",
                        "its size; and for a model its extent in ENU world units (x, y, z-up), measured",
                        "from the glb, null for an image. The bytes themselves are in the bucket.",
                    ]),
                ),
                marks(vec![("row".into(), Node::Str("asset_file".into()))]),
            ]
            .into_iter()
            .chain(files.entries().iter().cloned())
            .collect()),
        ),
    ]);
    let d = DataSpec {
        json: INGEST_JSON,
        ts: Some("ts/client/src/service/origin/ingest.spec.ts"),
        rs: Some("rust/spec/src/asset/ingest.spec.rs"),
        ..DataSpec::DEFAULT
    };
    table_outputs(&root(), &d, table, &[])
}
