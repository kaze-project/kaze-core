//! Emit the manifest wire-format definition as JSON Schema.
//!
//! The Rust types in `kaze_manifest::types` are the ground truth (the parser
//! is the law); this is their publishable projection. The committed copy at
//! `schema/manifest-v7.schema.json` is golden-checked in CI:
//!
//! ```sh
//! cargo run -p kaze-manifest --example gen_schema > schema/manifest-v7.schema.json
//! ```

fn main() {
    let mut v = kaze_manifest::json_schema();
    v["$id"] = "https://core.kaze-project.org/schema/manifest-v7.schema.json".into();
    v["title"] = "kaze manifest v7".into();
    println!("{}", serde_json::to_string_pretty(&v).expect("schema serializes"));
}
