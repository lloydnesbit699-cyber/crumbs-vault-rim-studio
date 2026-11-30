# Crumbs Vault RIM Studio — Rendered Identity Metashop

Sphere-and-circle HUD blending **Blender**, **Paint**, **Mesh AI**, and **Godot** into one immersive 3D workspace.

## Quick start (web)

Open `index.html` directly, or visit the GitHub Pages URL once enabled:
`https://lloydnesbit699-cyber.github.io/crumbs-vault-rim-studio/`

## Desktop (Tauri 2)

```bash
# prerequisites: Rust (rustup.rs), Node 18+
cargo install tauri-cli --version "^2"
cd desktop
cargo tauri dev      # live-reloading native window
cargo tauri build    # production installers for Win/Mac/Linux
```

The `tauri.conf.json` points at the GitHub Pages build so the desktop app
and web version stay in sync from one HTML source.

## HUD spec

- **Center orb** — anchor, tap to bloom the first ring
- **Domain ring** — Blender (indigo), Paint (amber), Mesh AI (emerald), Godot (rose)
- **Verb ring** — five actions per domain, tertiary rings for overflow
- **Emissive 3D panels** — parameter drawers anchored to the active object's bounding box
- **Bot console** — text fallback at the bottom edge

## File map

- `index.html` — the full 3D scaffold (single file, CDN-loaded Three.js + Tailwind)
- `desktop/` — Tauri 2 Rust shell
