# Central landing page (GitHub Pages)

Static marketing site for [Central](https://github.com/PoweredUpLabs/Central), published from the `gh-pages` orphan branch.

**Live URL:** https://poweredUpLabs.github.io/Central/

## Structure

- `index.html` — page markup
- `styles.css` — layout and typography (Option A · v3)
- `config.js` — download button targets and release label (`RELEASE`)
- `main.js` — wires download links and renders the release bracket label in the hero and footer
- `assets/screens/` — sanitized app screenshots (2× sources, displayed at 1×)
- `assets/graphics/` — SVG decorations from the design system

## Download URLs

Edit the top of `config.js`:

```javascript
const DOWNLOADS = {
  windows: "https://github.com/PoweredUpLabs/Central/releases",
  linux: "https://github.com/PoweredUpLabs/Central/releases",
};
```

Change `windows` or `linux` to a direct release asset URL when builds are published. No other files need to change.

## Release version and build stamp

Edit `RELEASE` at the top of `config.js`:

```javascript
const RELEASE = {
  version: "0.1.0",
  channel: "Alpha",
  build: "",
};
```

- **`version`** — SemVer shown as `v0.1.0` in the bracket label.
- **`channel`** — Shown in uppercase (e.g. `ALPHA`) in the hero and footer line.
- **`build`** — Staging/dev batch stamp (`vYY.MM.DDbX`, see `docs/versioning/versioning.md` on `staging`). Leave empty until a **0.1.0** staging build exists; then set e.g. `build: "v26.12.31b1"`. When empty, the site shows `[  ALPHA  ///  v0.1.0  ]`; when set, it appends `///  BUILD <stamp>`.

## Search indexing (internal testing)

`index.html` includes `<meta name="robots" content="noindex">` while the site is in internal testing.

**At public launch:** remove that meta tag (or set `content` to `index, follow`) so search engines may index the page.

## GitHub Pages

Source: branch `gh-pages`, folder `/` (root). An empty `.nojekyll` file disables Jekyll processing.

## Deploying updates

This branch is independent of `staging` and `main`. Update files here, commit, and push `gh-pages` only.

```bash
git checkout gh-pages
# edit, then:
git add -A && git commit -m "Update landing page"
git push origin gh-pages
```