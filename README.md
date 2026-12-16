# VODKA in-game settings and performance overlay

Community prototype 2.4 for [VODKA v0.7.6](https://github.com/skuza-oss/vodka/tree/0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc) on Windows. The proposal is to let people keep their launcher settings, use the same controls during play, and receive the overlay through normal updates. The classic interface would remain available.

[Search](#search-and-edit) · [Presets](#presets) · [F9](#performance-overlay) · [All sections](#settings-gallery) · [Source and checks](#source-and-checks)

These screenshots were rendered by the actual UI with fixtures. The numbers are illustrative. No game files, personal presets, installer, DLLs or compiled binaries are included.

## Search and edit

Press **Ctrl+F** or click the field in the header. Each result shows its original section and uses the same controls as the full settings page. Clearing the query restores the section, selection and scroll position. Closing F10 retains the query for the current game session.

![F10 search results for DLSS with inline quality controls](previews/search.png)

| Find actions by assigned key | Search in Russian |
| --- | --- |
| ![Space key matches](previews/search-key.png) | ![Russian sprint search](previews/bindings.png) |

## Presets

Save named configurations, compare them with the current settings and restore only the selected differences. Menu appearance and position stay independent of the selected preset.

| Browse presets | Save as a new preset |
| --- | --- |
| ![Preset picker](previews/presets.png) | ![Save as](previews/new-preset.png) |

![Select which settings to restore](previews/compare.png)

## Performance overlay

F9 cycles through **top → bottom → detailed → hidden**. The first figure shows rendered FPS. MFG shows the rate including generated frames. The detailed panel adds frame times, a graph, memory use and a suggested adjustment.

| Top center | Bottom center | Top right |
| --- | --- | --- |
| ![Top center](previews/f9-1.png) | ![Bottom center](previews/f9-2.png) | ![Detailed panel](previews/f9-3.png) |

Placement examples use a neutral 1280 × 720 canvas. Click an image for a larger view.

| Detailed view in Russian | Compact view, shader progress and memory warning |
| --- | --- |
| ![Detailed performance overlay](previews/performance.png) | ![Compact](previews/compact.png)<br><br>![Preparing shaders](previews/building.png)<br><br>![VRAM warning](previews/alert.png) |

## Settings gallery

| Display and video memory | HDR |
| --- | --- |
| ![Display](previews/display.png) | ![HDR](previews/hdr.png) |
| **Graphics** | **DLSS and frame generation** |
| ![Graphics](previews/graphics.png) | ![Upscaling](previews/dlss.png) |
| **Lighting and shadows** | **World and vehicles** |
| ![Lighting](previews/light.png) | ![World](previews/world.png) |
| **Controls** | **Key bindings** |
| ![Controls](previews/controls.png) | ![Key bindings](previews/keys.png) |
| **Experimental** | **Maintenance** |
| ![Experiments](previews/experimental.png) | ![Maintenance](previews/maintenance.png) |
| **Interface** | |
| ![Interface](previews/interface.png) | |

## Source and checks

The smallest useful upstream change would be cross-section F10 search with direct editing. [Search.cs](ui/Search.cs) handles matching and restoring selection. [Panel.cs](ui/Panel.cs) routes changes through the normal controls. [Presets.cs](ui/Presets.cs) and [Comparison.cs](ui/Comparison.cs) implement the picker and selective restore. [PerfPanel.cs](ui/PerfPanel.cs) draws F9.

The prototype uses a Windows WPF helper alongside the Rust runner. [runner.patch](runner.patch) is the implementation diff against commit `0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc`. It includes the host protocol, input routing, experimental fullscreen rendering, presets and performance telemetry. It also contains related changes to keyboard prompts and controls. Those could be reviewed separately. The official launcher itself is unchanged.

For review on Windows x64 with .NET Framework 4.8 and WPF, inspect and run [ui/panel-build.ps1](ui/panel-build.ps1) from a writable checkout. It compiles the helper and runs the F10 and F9 fixture checks. The captured menu data is in [ui/sample](ui/sample). No game is needed for those checks. To check the Rust diff without applying it, use `git apply --check /path/to/runner.patch` from the exact upstream checkout above. The helper is named `VodkaMenu.exe` and the patched runner looks for it next to `vodka.exe`.

The UI checks and patch applicability were verified locally. Fullscreen behavior, controller input, performance and graphics settings still need live validation across hardware. Some detailed F9 labels remain in Russian. This prototype is independent of the upstream project.

The runner changes are based on VODKA under [GPL-3.0-or-later](LICENSE). The menu uses [Lucide icons](LICENSE-Lucide).

