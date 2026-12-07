# beichen-tab

Independent Rust/WASM tablist, nametag, sidebar scoreboard, and bossbar plugin for BeichenMC with TAB-compatible configuration, placeholders, group sorting, and toggle commands.

Target runtime: **BeichenMC `v0.2.0-mc26.3`** (`beichenmc:plugin@0.14.0` + `beichenmc:team-nametag@0.1.0` / `wasm32-wasip2`).

## Features

- **Animated Tablist Header & Footer**: multi-line MiniMessage / legacy `&` formatting, timed frame rotation, per-world overrides, and built-in placeholders (`%player%`, `%world%`, `%world_id%`, `%online%`, `%max_players%`, `%tps%`, `%ping%`, `%group%`, `%prefix%`, `%suffix%`, `%x%`, `%y%`, `%z%`, `%health%`, `%max_health%`).
- **Group-Sorted Tablist & Floating Nametags**: deterministic weight/order scoreboard teams + `beichenmc:team-nametag@0.1.0` (`always`, `never`, `for-other-teams`) and per-world nametag hiding, reading primary group and rank prefix/suffix from the active permissions snapshot.
- **Per-World / Per-Group Sidebar Scoreboards**: priority-ordered boards with optional `||` right-aligned value columns and persistent per-player toggles (`/sb` / `/scoreboard toggle`).
- **Configurable Bossbars**: color, style, animated frames, static or dynamic progress (`tps`, `online`, `health`, or `0.0..=1.0`), world/permission filters, and `/bossbar toggle`.
- **Zero-Redundancy Packet Diffing**: unchanged header/footer, tablist names, team definitions, sidebar rows, and bossbars emit zero packets; the periodic refresh timer stops automatically when 0 players are online.

## Commands & Permissions

| Command | Permission | Description |
|---|---|---|
| `/tab reload` | `tab.reload` / `tab.admin` | Reload `plugins/tab/config.yml` and refresh all viewers |
| `/tab debug [player]` | `tab.debug` / `tab.admin` | Inspect resolved group, team, sidebar, and bossbar state |
| `/tab scoreboard [toggle\|on\|off]` / `/sb` / `/scoreboard toggle` | `tab.scoreboard.toggle` | Toggle personal sidebar scoreboard |
| `/tab bossbar [toggle\|on\|off]` / `/bossbar toggle` | `tab.bossbar.toggle` | Toggle personal bossbars |

## Build & Test

```bash
rustup target add wasm32-wasip2
cargo build --release -p tab --target wasm32-wasip2
```

Output component: `target/wasm32-wasip2/release/tab.wasm` (deploy alongside `tab/plugin.toml` as `tab.toml`).

### Host unit tests (`tab-core`)

```bash
cargo test --target x86_64-pc-windows-gnu -p tab-core
```

## Interoperability Notice

This is an independent Rust implementation built for BeichenMC. No upstream source code is copied or bundled. Not affiliated with or endorsed by TAB or its authors.

## License

MIT License (see `LICENSE`).
