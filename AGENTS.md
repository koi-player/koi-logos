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

## Publishing

Publishing is done by hand, on a machine with a graphics driver:

1. Change the logo, then `cargo run --release` and look at every picture in `dist/`.
2. `cargo run --release -- --publish vX.Y.Z` (the next version; it refuses one already in `docs/`).
3. Commit `docs/` and the code, signed; `git tag -s vX.Y.Z` on that commit; push `main` and the tag. Pages serves `docs/` from `main` within a minute or two.
4. A program that ships the pictures (Koi's `crates/app/assets/brand`) copies `docs/vX.Y.Z/<logo>/` and moves its `koi-brand` pin to that commit.

GitHub's own runners have no GPU, which is why there is no workflow. To automate it later, a workflow on a tag push would run `--publish` and commit `docs/`, and it needs:

- **A runner that can draw the glass:** OpenGL 3.1 or newer and a display for winit (on a headless Linux box, Xvfb). A self-hosted runner on a machine with a GPU works; Mesa's software rendering (llvmpipe) under Xvfb might work on GitHub's own runners and is worth trying first, since it needs no machine of ours.
- **Signed commits:** the runner's commit must show Verified, so either a signing key it holds (a deploy key used only for signing) or committing through GitHub's API, which GitHub signs itself.
- **For a self-hosted runner on this public repo:** trigger only on tag pushes, set "require approval for all outside collaborators" for fork pull requests, and run the runner in a locked-down container with nothing else of ours in reach. A pull request from a fork can otherwise change a workflow to run its own code on our machine.
