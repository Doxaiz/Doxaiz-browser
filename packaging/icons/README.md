# App icon

`doxaiz-1024.png` is the Doxaiz app mark master: the crystal-D artwork
(1024 px, transparent margins) supplied for this project. Render all platform
icons with `tools/render-doxaiz-icons.mjs` (requires pinned `sharp@0.35.6`; see that script's
header for the one-time setup).

- macOS: `crates/app/resources/mac/doxaiz.icns` (bundle icon)
- Linux: `packaging/linux/doxaiz.png` (512 px, next to the `.desktop` file)
- Windows: `packaging/windows/doxaiz.ico` (shipped next to the runtime executable
  and embedded in it by `scripts/windows/brand-exe.ps1`)
- Sidebar UI: `crates/ui/web/src/assets/icon.png` (Settings → About and the
  in-app `ProductMark`, 128 px)
