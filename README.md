# Coffee brewer

A touchscreen user interface for a coffee brewer, built with [Rust](https://www.rust-lang.org/) and [Slint](https://slint.dev/) for an 800×480 display.

## Made from a Penpot design with AI

This project was created 100% from a [Penpot](https://penpot.app/) design file using AI. No code or artwork was written by hand:

1. **Design.** An AI assistant designed every screen directly in Penpot through the Penpot MCP server. It set the colours, typography, coffee icons, café background, illustrations and prototype transitions.
2. **Port.** The assistant read the Penpot boards and turned them into Slint code. It took the positions, sizes, colours and copy from the boards and exported the artwork as SVG.
3. **Check.** Each Slint screen was rendered offscreen and compared with the Penpot board it came from.

The design file is [Main screen.penpot](./Main%20screen.penpot). Import it into Penpot to view the boards and run the prototype.

## Screens

| Screen | Penpot board | What it does |
| --- | --- | --- |
| Intro | Intro screen | Welcome screen with a **Get started** button |
| Brewer | Coffee Machine — AppWindow (Slint) | Choose a coffee, set strength and cup size, add milk or sugar, then brew |
| Brewing | Brewing screen — Pour A / Pour B | Animated pour that alternates between the two frames while the coffee brews |
| Coffee ready | Brew complete screen | Tells the user to take their cup, with a handwritten "Have a great day!" |

Screens fade into each other over 350 ms, the same transition as the Penpot prototype.

## Project layout

```text
Main screen.penpot     Penpot design file (source of truth)
ui/app_window.slint    All screens and custom components
ui/assets/             SVG artwork exported from Penpot
ui/assets/fonts/       Caveat handwriting font (SIL Open Font License)
src/main.rs            App logic: status timer, brew timing, interaction test
build.rs               Compiles the Slint UI at build time
```

## Build and run

You need a recent stable Rust toolchain (edition 2024).

```sh
cargo run
```

Run the interaction test, which drives the UI offscreen through the intro, brewer and brewing screens:

```sh
cargo test
```

Brewing is simulated: a brew takes 3 seconds plus 10 ms per millilitre. Replace the timer in `src/main.rs` with the machine's real "brew finished" signal.

### Cross-compiling for ARM64 Linux

On Debian/Ubuntu:

```sh
sudo dpkg --add-architecture arm64
sudo apt update
sudo apt install gcc-aarch64-linux-gnu pkg-config libfontconfig-dev:arm64
rustup target add aarch64-unknown-linux-gnu

CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
PKG_CONFIG_ALLOW_CROSS_aarch64_unknown_linux_gnu=1 \
PKG_CONFIG_LIBDIR_aarch64_unknown_linux_gnu=/usr/lib/aarch64-linux-gnu/pkgconfig:/usr/share/pkgconfig \
cargo build --release --target aarch64-unknown-linux-gnu
```

## Fonts

The UI uses Inter. Install it on the target device, otherwise Slint falls back to a system font. The handwritten salutation uses [Caveat](https://github.com/googlefonts/caveat), which is bundled with the app and licensed under the SIL Open Font License. The licence is in [ui/assets/fonts/OFL.txt](./ui/assets/fonts/OFL.txt).

## Licence

This project is licensed under the [GNU General Public License v3.0 only](./LICENSE) (`GPL-3.0-only`).

The licence follows from the packages the app uses:

- **Slint** is available under GPL-3.0-only, the Slint Royalty-free licence or a commercial licence. The Royalty-free licence doesn't cover embedded devices such as this brewer, so the app uses Slint under GPL-3.0-only. To ship a closed-source build, buy a [commercial Slint licence](https://slint.dev/pricing) instead.
- **Other Rust dependencies** use permissive licences that are compatible with GPL-3.0: MIT, Apache-2.0, BSD, Zlib, ISC, BSL-1.0, Unicode-3.0, Unlicense and CC0. Each crate's licence is listed in its package metadata; run `cargo metadata` to see them.
- **Caveat font** (bundled) is licensed separately under the [SIL Open Font License 1.1](./ui/assets/fonts/OFL.txt). The OFL allows bundling the font with GPL software, but the font itself stays under the OFL.

If you distribute the app, for example on a device, you must also provide its complete source code under GPL-3.0.
