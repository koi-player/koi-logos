//! `koi-logos`: renders each of Koi's logos into a package of pictures,
//! drawn by `koi-brand` with the real glass on OpenGL.
//!
//! ```text
//! cargo run --release -- [logo …] [--out <folder>]
//! ```
//!
//! With no logo named it makes them all; the packages go in `dist/<logo>/`
//! unless `--out` says otherwise. Every picture is drawn at four times its
//! size and scaled down, so no edge shows a pixel step. It needs a machine
//! with a graphics driver.

mod picture;
mod render;

use std::path::PathBuf;
use std::process::ExitCode;

use koi_brand::logo;

fn main() -> ExitCode {
    let mut out = PathBuf::from("dist");
    let mut logos = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--out" {
            let Some(folder) = args.next() else {
                eprintln!("--out needs a folder");
                return ExitCode::FAILURE;
            };
            out = PathBuf::from(folder);
        } else if let Some(found) = logo::named(&arg) {
            logos.push(found);
        } else {
            let known: Vec<_> = logo::ALL.iter().map(|l| l.name).collect();
            eprintln!("no logo called {arg:?}; there are: {}", known.join(", "));
            return ExitCode::FAILURE;
        }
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
