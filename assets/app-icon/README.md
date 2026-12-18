# SnipeFilm app icon

Rendered from the SnipeFilm masters (`SNIPEFilm-icon.png` in the Snipe brand export). The two
SVGs are vector traces of the raster master; the PNGs, `.ico`, `.icns` and hicolor entries are
rendered from the same art. Regenerate with `scripts/snipefilm_icons.py`.

## Files

| File | What | Used by |
|---|---|---|
| `snipefilm.svg` | master (vector trace) | source for everything below |
| `snipefilm-small.svg` | lighter variant (vector trace) | `hicolor/scalable` |
| `snipefilm-1024.png` | full tile, 1024 px | docs, store listings |
| `hicolor/<size>/apps/com.snipebrowser.snipefilm.png` | 16-512 px PNGs | Linux packages; the 256 px one is the runtime window icon and the README icon |
| `snipefilm.ico` | Windows icon (16-256 px) | embedded in the `.exe` |
| `snipefilm.icns` | macOS icon (16-1024 px) | the `.app` bundle |
