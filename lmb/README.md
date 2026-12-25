# LMB integration for 0.8.1

This is a community implementation for Windows x64. It targets the [0.8.1 tag](https://github.com/larp-more-better/larp-more-better/tree/v0.8.1) of Larp More Better. The tracked `overlay/` directory follows the upstream layout and contains only changed or added files. It is intended for source review. No executable is required to inspect it.

## Where to start

| Feature | Files |
| --- | --- |
| Russian locale and fallback | [Russian catalog](overlay/launcher/locales/ru.json) · [Launcher lookup](overlay/launcher/crates/larp-ui/src/i18n.rs) · [In-game lookup](overlay/crates/larp-ui/src/i18n.rs) |
| Launcher layout and profiles | [Home and navigation](overlay/launcher/apps/larp-launcher/src/gui/amber_paint.rs) · [Actions](overlay/launcher/apps/larp-launcher/src/gui/amber.rs) · [Profile storage](overlay/launcher/crates/larp-settings-core/src/profiles.rs) |
| Themes | [Shared palette](overlay/crates/larp-ui/src/appearance.rs) · [Color picker](overlay/launcher/apps/larp-launcher/src/gui/appearance.rs) · [In-game preview](overlay/launcher/apps/larp-launcher/src/gui/appearance_paint.rs) |
| F9 and F10 | [Panel rendering](overlay/crates/larp-ingame-ui/src/amber.rs) · [Input and state](overlay/crates/larp-ingame-ui/src/shell.rs) · [Frame history](overlay/crates/larp-ingame-ui/src/telemetry.rs) |
| Migration | [Local profile importer](overlay/launcher/apps/larp-launcher/examples/vpimport.rs) · [Installer](installer/Lmb.cs) |

The palette is stored as a preset number or an RGB value in `vp-theme.txt` alongside the launcher. The in-game renderer reads the current choice from an atomic value. A background watcher observes file changes. The UI language is stored separately in `vp-language.txt`. Personal presets live under `presets/` and are independent of these preferences.

The translation uses English strings as lookup keys. New or changed strings can fall back to English. More stable message IDs and review by native speakers would help upstream integration. A full installer also carries VODKA-specific code which is unrelated to the LMB UI.

## Build from source

1. Download the [complete source bundle](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2.3/Vodka-Patch-0.9.2.3-source.zip) and extract it to a new short path on Windows x64.
2. Install PowerShell 7, Git, Rust 1.98.1 via rustup with MSVC, Visual Studio C++ Build Tools, Windows SDK with DXC and RC, Python 3, Node.js, pnpm and the .NET Framework 4.x tools. Network access may be required to populate dependency caches.
3. From the extracted root run `pwsh -File ./build-universal.ps1`. The output is in `lmb/installer/`. The older `build.ps1` builds the VODKA component. The universal build adds the two LMB CPU variants, launcher and migration utility. The published Windows release uses the verified VODKA payload from 0.9.2. Binary hashes can differ between machines, toolchains and build times.

The full bundle includes the VODKA baseline and the modified LMB tree in `lmb/source/`. To inspect only LMB, work inside that directory. The following checks do not require game content.

```powershell
cargo +1.98.1 test --locked -p larp-ui --lib appearance_
Set-Location launcher
cargo +1.98.1 test --locked -p larp-launcher --bin larp-launcher universal_ -- --test-threads=1
```

## Attribution

- [Larp More Better](https://github.com/larp-more-better/larp-more-better) and our changes to its code are available under the project's [GNU GPL](LICENSE). Changes for this release include launcher layout, localization, profiles, key bindings, themes, performance HUD and settings panels.
- The translation mechanism was adapted from [suckbus/LarpMoreBetter-zh-CN](https://github.com/suckbus/LarpMoreBetter-zh-CN/tree/main/v0.8.1) under the GNU GPL. The Russian catalog includes machine-assisted translations and manual edits.
- The embedded launcher and overlay fonts use [Manrope, SIL OFL](Manrope-OFL.txt). Some upstream resource paths retain the original Inter filenames.
- The illustrated launcher banner was generated for this community project. It is separate from the code. No rights to third-party characters or trademarks are claimed. No endorsement by the LMB or VODKA teams is implied.
