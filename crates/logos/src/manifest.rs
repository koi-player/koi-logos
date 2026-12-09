//! `manifest.json`: what a set of packages holds, each logo with its title
//! and its pictures. A release carries it, and the site lists a version's
//! pictures from it, since a picture added later isn't in the versions
//! before it.

use std::fmt::Write as _;
use std::path::Path;

use koi_brand::Logo;

/// Writes `out/manifest.json` for the packages of `logos` in `out/<logo>/`.
pub(crate) fn write(out: &Path, logos: &[Logo]) -> Result<(), String> {
    let mut json = String::from("{\n  \"logos\": [\n");
    for (n, logo) in logos.iter().enumerate() {
        let files = files_in(&out.join(logo.name))?;
        let comma = if n + 1 < logos.len() { "," } else { "" };
        let _ = writeln!(
            json,
            "    {{ \"name\": \"{}\", \"title\": \"{}\", \"files\": [{files}] }}{comma}",
            logo.name, logo.title
        );
    }
    json.push_str("  ]\n}\n");
    std::fs::write(out.join("manifest.json"), json).map_err(|e| format!("manifest.json: {e}"))
}

/// The pictures in `folder`, sorted and quoted for JSON.
fn files_in(folder: &Path) -> Result<String, String> {
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    files.sort();
    let quoted: Vec<String> = files.iter().map(|f| format!("\"{f}\"")).collect();
    Ok(quoted.join(", "))
}
