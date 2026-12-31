// pxl-tool/asset/table.rs

//! The ingested-asset table, written as the JSON the spec renders from.

use std::fmt::Write;

use crate::spec::mark;

pub struct Row {
    pub path: String,
    pub key: String,
    pub bytes: u32,
    pub extent: Option<[f64; 3]>,
}

/// The table as `spec/spec/asset/ingest.json5`, laid out as prettier lays it
/// out, which `cargo spec` renders into the host's table and the catalog (pxl-tool `spec/ingest.rs`, `spec/catalog.rs`).
pub fn render_json(rows: &[Row], symbols: &[String]) -> String {
    let string = |s: &str| format!("{s:?}");
    let doc = [
        mark("asset/content/", "pxl-tool bin/asset.rs").as_str(),
        "Every shipped file by its path under asset/content/, in the ingest's sorted",
        "order, which numbers it after ASSET from 1: its bucket key (the",
        "SHA-256 of its bytes, which where it lies does not change), its size, and for",
        "a model its extent in ENU world units, measured from the glb. Then the place",
        "symbols, Maki's,",
        "which the client carries in its binary: each by its file's name as Maki gives",
        "it, in the order of their masks, which numbers each from 1.",
    ]
    .join("\n");
    let mut out = String::with_capacity(rows.len() * 200);
    let _ = writeln!(
        out,
        "{{\n  $description: {},\n  files: {{\n    $value: [",
        string(&doc)
    );
    for r in rows {
        let _ = writeln!(
            out,
            "      {{\n        path: {},\n        key: {},\n        bytes: {},",
            string(&r.path),
            string(&r.key),
            r.bytes
        );
        match r.extent {
            Some(e) => {
                let _ = writeln!(
                    out,
                    "        extent: {{ $value: [{}, {}, {}], $type: \"f64\" }},",
                    e[0], e[1], e[2]
                );
            }
            None => out.push_str("        extent: null,\n"),
        }
        out.push_str("      },\n");
    }
    out.push_str("    ],\n    $type: \"u32\",\n  },\n  symbols: {\n    $value: [\n");
    for s in symbols {
        let _ = writeln!(out, "      {},", string(s));
    }
    out.push_str("    ],\n  },\n");
    out.push_str("}\n");
    out
}
