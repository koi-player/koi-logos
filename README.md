# koi-logos

Koi's logos, drawn with the real Liquid Glass from
[koi-glass](https://github.com/koi-player/koi-glass). There are no SVG
masters: the lens is glass that bends and blurs what is behind it, which a
vector file cannot hold, so every picture is rendered from code.

- The `koi-brand` crate draws the logos in egui: the wordmark, the app tile,
  the lockup (the wordmark with a word under it), and the wordmark building
  itself for a splash. Koi draws its logo live with it, and the pictures here
  are rendered from the same code.
- The `koi-logos` program renders each logo's package of pictures.
- The `koi-brand-icons` crate holds Koi's app icon as pictures
  (`icon.ico`, `icon-256.png`), for a build that puts it in an executable,
  where nothing can draw yet.

## The logos

| Logo | Lens | Package |
| --- | --- | --- |
| `koi` | play | icons, wordmarks |
| `koi-enhanced` | plus | icons, wordmarks, lockups, plugin catalogue thumbnails |

A new logo is a `Logo` in `crates/brand/src/logo.rs`, added to `ALL`.

## A package

```sh
cargo run --release                     # every logo, into dist/<logo>
cargo run --release -- koi-enhanced     # one
cargo run --release -- koi --out pics   # somewhere else
```

Beside the packages, `manifest.json` lists each logo's title and pictures.
Each package holds:

- `icon-1024.png` and `icon-512.png` down to `icon-16.png`: the app tile, its
  corners see-through; `icon.ico` holds the sizes up to 256.
- `wordmark-{dark,light}-{2560,1280}.png`: the wordmark on the night and on
  the day.
- With a word: `lockup-{dark,light}-{2560,1280}.png`.
- For a server plugin: `catalog-1280x720.png` and `catalog-640x360.png`, the
  thumbnail Jellyfin's plugin catalogue shows.
- For the brand's own logo: `brand-sheet-{dark,light}.png`, its colours,
  anatomy, type and uses on one page.

Every picture is drawn four times larger than it ships and scaled down, so
edges and the glass stay smooth. Rendering needs OpenGL: a graphics driver,
or Mesa's software one.

## Releases

CI renders every release; no picture is kept in git. A signed tag `vX.Y.Z`
on `main` starts it: GitHub's Windows runner renders every logo with Mesa's
software OpenGL (pinned, so every run gives the same bytes) and publishes
them as the tag's [GitHub Release](https://github.com/koi-player/koi-logos/releases):
each picture as `<logo>-<picture>`, a `<logo>.zip` per package, and
`manifest.json`. The site, [logos.koi-player.app](https://logos.koi-player.app),
is then built from every release: the page in `site/` and each version's
packages.

```text
https://logos.koi-player.app/<logo>/<picture>          the latest
https://logos.koi-player.app/vX.Y.Z/<logo>/<picture>   one version, for good
```

## Checks

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
```

CI runs them on every push, renders every logo, and fails if the icons in
`koi-brand-icons` aren't what the commit draws; it then hands over the right
ones as the run's `icons` artifact.

## Licence

The code is GPL-3.0-or-later, as Koi. The typefaces in
`crates/brand/assets` are Nunito and Inter, under the SIL Open Font License
beside them.
