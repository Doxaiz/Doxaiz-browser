# App icon

`doxaiz.svg` is the original Doxaiz app mark: a forward-moving D monogram,
not an adaptation of Magnetite's former iron-ring artwork. Render all platform
icons with `tools/render-doxaiz-icons.mjs` (requires pinned `sharp@0.35.6`; see that script's
header for the one-time setup).

- macOS: `crates/app/resources/mac/doxaiz.icns` (bundle icon)
- Linux: `packaging/linux/doxaiz.png` (512 px, next to the `.desktop` file)
- Windows: `packaging/windows/doxaiz.ico` (shipped next to the runtime executable
  and embedded in it by `scripts/windows/brand-exe.ps1`)
- Sidebar UI: `crates/ui/web/src/assets/icon.png` (Settings → About, 128 px)
