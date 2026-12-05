//! `koi-logos`: renders each of Koi's logos into a package of pictures,
//! drawn by `koi-brand` with the real glass on OpenGL.
//!
//! ```text
//! cargo run --release -- [logo …] [--out <folder>]     look at them
//! cargo run --release -- --publish vX.Y.Z              release them all
//! ```
//!
//! With no logo named it makes them all; the packages go in `dist/<logo>/`
//! unless `--out` says otherwise. `--publish` renders every logo into
//! `docs/`, the site at logos.koi-player.app (see `publish.rs`). Every
//! picture is drawn at four times its size and scaled down, so no edge
//! shows a pixel step. It needs a machine with a graphics driver.

mod picture;
mod publish;
mod render;
mod sheet;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use koi_brand::logo;

fn main() -> ExitCode {
    let mut out = PathBuf::from("dist");
    let mut version = None;
    let mut logos = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--out" || arg == "--publish" {
            let Some(value) = args.next() else {
                eprintln!("{arg} needs a value");
                return ExitCode::FAILURE;
            };
            if arg == "--out" {
                out = PathBuf::from(value);
            } else {
                version = Some(value);
            }
        } else if let Some(found) = logo::named(&arg) {
            logos.push(found);
        } else {
            let known: Vec<_> = logo::ALL.iter().map(|l| l.name).collect();
            eprintln!("no logo called {arg:?}; there are: {}", known.join(", "));
            return ExitCode::FAILURE;
        }
    }
    if let Some(version) = version {
        // A release is every logo, so the site lists them all.
        return match publish::release(Path::new("docs"), &version, &logo::ALL) {
            Ok(made) => {
                println!("{version}: {made} pictures in docs/{version}, now the latest");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }
    if logos.is_empty() {
        logos.extend(logo::ALL);
    }
    for logo in logos {
        let folder = out.join(logo.name);
        match render::package(logo, &folder) {
            Ok(files) => println!("{}: {} pictures in {}", logo.name, files, folder.display()),
            Err(error) => {
                eprintln!("{}: {error}", logo.name);
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
