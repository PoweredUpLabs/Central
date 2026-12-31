# Central landing page (GitHub Pages)

Static marketing site for [Central](https://github.com/PoweredUpLabs/Central), published from the `gh-pages` orphan branch.

**Live URL:** https://poweredUpLabs.github.io/Central/

## Structure

- `index.html` — page markup
- `styles.css` — layout and typography (Option A · v3)
- `config.js` — download button targets
- `main.js` — wires download links from `config.js`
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