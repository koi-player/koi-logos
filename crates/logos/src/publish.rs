//! Publishing a release into `docs/`, which GitHub Pages serves at
//! logos.koi-player.app: each logo's package under `docs/<version>/<logo>/`
//! for good, a copy of the newest under `docs/<logo>/`, and `logos.json`,
//! which the landing page reads to list them.

use std::fmt::Write as _;
use std::path::Path;

use koi_brand::Logo;

use crate::render;

/// Renders every logo in `logos` into `site/<version>/`, makes it the latest
/// and rewrites the list. Returns how many pictures it made.
pub(crate) fn release(site: &Path, version: &str, logos: &[Logo]) -> Result<usize, String> {
    if !is_version(version) {
        return Err(format!("{version:?} is not a version like v1.2.3"));
    }
    let pinned = site.join(version);
    if pinned.exists() {
        return Err(format!(
            "{} exists: a published version never changes; pick a new one",
            pinned.display()
        ));
    }
    let mut made = 0;
    for logo in logos {
        let folder = pinned.join(logo.name);
        made += render::package(*logo, &folder)?;
        let latest = site.join(logo.name);
        if latest.exists() {
            std::fs::remove_dir_all(&latest).map_err(|e| format!("{}: {e}", latest.display()))?;
        }
        copy_folder(&folder, &latest)?;
    }
    std::fs::write(site.join("logos.json"), list(site, version, logos)?)
        .map_err(|e| format!("logos.json: {e}"))?;
    Ok(made)
}

/// `v` and three numbers: what a release is called.
fn is_version(name: &str) -> bool {
    name.strip_prefix('v').is_some_and(|rest| {
        let parts: Vec<_> = rest.split('.').collect();
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    })
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        std::fs::copy(entry.path(), to.join(entry.file_name()))
            .map_err(|e| format!("{}: {e}", entry.path().display()))?;
    }
    Ok(())
}

/// `logos.json`: the newest version, every version published, and each
/// logo with its pictures.
fn list(site: &Path, latest: &str, logos: &[Logo]) -> Result<String, String> {
    let mut versions: Vec<String> = std::fs::read_dir(site)
        .map_err(|e| format!("{}: {e}", site.display()))?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_version(name))
        .collect();
    // Newest first, by number rather than by text.
    versions.sort_by_key(|v| {
        std::cmp::Reverse(
            v[1..]
                .split('.')
                .map(|n| n.parse::<u32>().unwrap_or(0))
                .collect::<Vec<_>>(),
        )
    });
    let mut json = String::from("{\n");
    let _ = writeln!(json, "  \"latest\": \"{latest}\",");
    let quoted: Vec<String> = versions.iter().map(|v| format!("\"{v}\"")).collect();
    let _ = writeln!(json, "  \"versions\": [{}],", quoted.join(", "));
    json.push_str("  \"logos\": [\n");
    for (n, logo) in logos.iter().enumerate() {
        let files = files_in(&site.join(logo.name))?;
        // What each version holds, since a picture added later isn't in the
        // versions before it.
        let mut pinned = Vec::new();
        for version in &versions {
            let folder = site.join(version).join(logo.name);
            if folder.is_dir() {
                pinned.push(format!("\"{version}\": [{}]", files_in(&folder)?));
            }
        }
        let comma = if n + 1 < logos.len() { "," } else { "" };
        let _ = writeln!(
            json,
            "    {{ \"name\": \"{}\", \"title\": \"{}\", \"files\": [{files}],\n      \"pinned\": {{ {} }} }}{comma}",
            logo.name,
            logo.title,
            pinned.join(", ")
        );
    }
    json.push_str("  ]\n}\n");
    Ok(json)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_v_and_three_numbers_is_a_version() {
        assert!(is_version("v0.2.0"));
        assert!(is_version("v10.0.12"));
        assert!(!is_version("0.2.0"));
        assert!(!is_version("v0.2"));
        assert!(!is_version("v0.2.x"));
        assert!(!is_version("koi"));
    }
}
