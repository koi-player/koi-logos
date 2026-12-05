# AGENTS.md — how to work on koi-logos

Koi's logos: `koi-brand` draws them, `koi-logos` renders their packages. Read the README first. If you change how this repo works, change this file in the same change.

- **No vector logos.** The lens is real glass; a picture of it is rendered from `koi-brand` through koi-glass, never drawn by hand or exported to SVG.
- **One drawing.** Koi draws its logo live with `koi-brand`, and the packages come from the same functions. Never fork a logo's shape into another repo.
- **koi-glass and egui move with Koi.** Pin the same koi-glass commit and egui version Koi pins; egui types cross between them.
- **A change to a logo is a new release.** Look at `dist/` first, then `cargo run --release -- --publish vX.Y.Z`, commit `docs/`, tag the commit `vX.Y.Z`. Never change a published `docs/vX.Y.Z/`: its paths on logos.koi-player.app are promised for good.
- **The landing page is `docs/index.html`**, plain HTML and a little script that reads `docs/logos.json`; no build step and no workflow.
- **Every commit and tag is signed** with the GoofyCatboy key (`user.signingkey` in this repo's own config); GitHub must show it Verified.
- **Look before you ship.** Open the icon at 512 and 32, a wordmark, and for a plugin the catalogue thumbnail; "it rendered" is not done.
- **No `unsafe`, no `unwrap`, `expect` or `panic!` outside tests**, but a rare `expect` with its reason.
- **Comments say why, in their own words.** Never point at a plan, an issue or a doc that may move.
- **Before a merge:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test` pass.
- **Commit only when asked**, in Conventional Commits, as the repo's configured identity. Never a personal name, account, email or domain.
