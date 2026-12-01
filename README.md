<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="opezdolsense" src="assets/banner-dark.png" height="72">
  </picture>

  <p>Internal mod for Pixel Gun 3D PC Edition written in Rust with an in-game ImGui menu.</p>

  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>

  <img alt="opezdolsense preview" src="assets/preview.jpg" width="800">
</div>

## Features

- **Aim**: Aimbot, Silent Aim, Auto Fire, FOV circle, visibility & team checks, prediction, hitbox selector.
- **Anti-Aim**: Pitch & Yaw presets with configurable spin speed.
- **Weapon**: No Spread, No Recoil, X-Ray Scopes, Instant Charge, Infinite Ammo, Criticals, Anti-Barrier, On-Hit Effects.
- **Player**: Air Movement Boost, Double Jump, Speed Boost, Anti-Headshot, Status Immunities.
- **Visuals**: FOV Changer and Third Person camera.
- **ESP**: Separate Enemies and Teammates groups with custom colors, boxes, tracers, names, health bars, and distance limit.
- **Misc**: Watermark, Save/Load configs, clean DLL unload.

## Controls

| Key | Action |
| --- | --- |
| `DELETE` | Toggle menu |
| `END` | Unload DLL |

## Build

Requires `rustup`, `x86_64-pc-windows-msvc`, and [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) on Linux.

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

Output: `target/x86_64-pc-windows-msvc/release/pg3d_internal.dll`.

## Usage (Linux / Proton)

Put the [`lancet`](https://github.com/theremila/Lancet) binary in the project root, start the game, and run:

```sh
./inject.sh
```

## Development

```sh
./scripts/test.sh aim
./scripts/check.sh
python3 scripts/sdk_reference.py
```

Tests are grouped under `tests/<subsystem>`. Generated SDK headers cover the full
Cpp2IL dump in [PG3D-SDK](https://github.com/theremila/PG3D-SDK).
Clone it beside this project, or set `PG3D_SDK_REPO` to its location.
The full check requires a matching local dump; see [SDK setup](docs/porting.md#local-dump-setup).
See [architecture](docs/architecture.md) for module and test ownership.

## License

[MIT License](LICENSE)
