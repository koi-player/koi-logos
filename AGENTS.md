# AGENTS.md — how to work on koi-logos

Koi's logos: `koi-brand` draws them, `koi-logos` renders their packages. Read the README first. If you change how this repo works, change this file in the same change.

- **No vector logos.** The lens is real glass; a picture of it is rendered from `koi-brand` through koi-glass, never drawn by hand or exported to SVG.
- **One drawing.** Koi draws its logo live with `koi-brand`, and the packages come from the same functions. Never fork a logo's shape into another repo.
- **koi-glass and egui move with Koi.** Pin the same koi-glass commit and egui version Koi pins; egui types cross between them.
- **A change to a logo is a new release** (below). Never change or delete a published release: its paths on logos.koi-player.app are promised for good.
- **CI makes every picture, never a developer's machine.** Pictures come from Mesa's software OpenGL at a pinned version, which gives the same bytes on every run; a GPU's differ by a level or two. Render locally only to look.
- **No picture is kept in git**, but `crates/icons/koi/` (`koi-brand-icons`): the two app icons a program's build needs without a network. CI checks on every push that they are what the commit draws.
- **The landing page is `site/index.html`**, plain HTML and a little script that reads `logos.json`, which the Pages workflow writes from the releases.
- **Every commit and tag is signed** with the GoofyCatboy key (`user.signingkey` in this repo's own config); GitHub must show it Verified.
- **Look before you ship.** Open the icon at 512 and 32, a wordmark, and for a plugin the catalogue thumbnail; "it rendered" is not done.
- **No `unsafe`, no `unwrap`, `expect` or `panic!` outside tests**, but a rare `expect` with its reason.
- **Comments say why, in their own words.** Never point at a plan, an issue or a doc that may move.
- **Before a merge:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test` pass.
- **Commit only when asked**, in Conventional Commits, as the repo's configured identity. Never a personal name, account, email or domain.

## Publishing

1. Change the logo; `cargo run --release` and look at every picture in `dist/`.
2. Push to `main`. If the Koi tile changed, Check fails and hands over the new icons: `gh run download <run> -n icons -D crates/icons/koi`, commit them, push.
3. `git tag -s vX.Y.Z` on a commit Check passed, and push the tag. Release renders every logo, publishes the tag's GitHub Release (each picture as `<logo>-<file>`, `<logo>.zip`, `manifest.json`), and rebuilds the site.
4. A program that uses the logo moves its `koi-brand` (and `koi-brand-icons`) pin to that commit.

The workflows:

- `render.yml`: the checks, the render on Windows with Mesa 26.3.1 (llvmpipe), and the icons guard. Moving Mesa may change every picture by a level, so it is a release of its own.
- `check.yml`: `render.yml` on every push to `main` and every pull request.
- `release.yml`: on a `vX.Y.Z` tag, `render.yml`, then the release, then asks Pages to rebuild (a release made with the job's token starts no workflow by itself).
- `pages.yml`: `site/` plus every release's zips at `vX.Y.Z/<logo>/`, the newest also at `<logo>/`, and `logos.json`; deployed to Pages, whose source is GitHub Actions.
