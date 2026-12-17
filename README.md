# Vodka Patch 0.7.7

**[Скачать для Windows x64 · 18,7 МиБ](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.7.7/Vodka-Patch-0.7.7.exe)** · [Страница выпуска и SHA-256](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/tag/v0.7.7) · [English](#installation)

Неофициальное меню для **[VODKA 0.7.7](https://github.com/skuza-oss/vodka/releases/tag/v0.7.7)**. С этого выпуска номер патча совпадает с версией VODKA. Прежнее название этой сборки — Vodka Patch 2.5. Это проект сообщества, не связанный с командой VODKA.

### Установка

1. Установите VODKA 0.7.7, откройте лаунчер и завершите начальную настройку. Для Americas Launcher сначала соберите раннер 0.7.7.
2. Закройте игру и лаунчеры. Скачайте EXE выше. Файл без цифровой подписи. Контрольная сумма опубликована в выпуске.
3. Запустите установщик, проверьте выбранные папки и нажмите **«Установить»**. Запускайте игру привычным способом.

**Что изменится.** Для VODKA установщик заменит лаунчер и ядро модифицированными версиями и добавит VodkaMenu.exe. Для Americas обновится только раннер с меню. При использовании обоих лаунчеров раскладка общая. При ошибке установки изменения откатываются. Постоянные резервные копии не создаются. Если нужен независимый откат, заранее сохраните свои настройки и профили.

**F10** открывает настройки, **Ctrl+F** ищет параметры и привязки клавиш. Изменения автоматически сохраняются в выбранном общем профиле VODKA. Для экспериментов сначала выберите **«Сохранить как…»**. Во время игры переключайте профиль из F10. В Americas остаётся ручное сохранение. Некоторые настройки вступают в силу после перезапуска.

**F9** переключает счётчик сверху, снизу, подробную панель справа и скрытый режим. **F11** управляет предупреждениями. При переходе с 0.7.6 возможна разовая подготовка шейдеров и конвейеров. Сохраните имеющийся кэш.

### Installation

[Download the Windows x64 installer](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.7.7/Vodka-Patch-0.7.7.exe) for **VODKA v0.7.7 only**. Independent community release, formerly called Vodka Patch 2.5. The installer is in Russian. The settings menu supports English and Russian. Some F9 labels are still in Russian.

Configure the stock launcher first, or build the matching runner in Americas Launcher. Close the game and launchers, verify the release checksum and run the installer. Select the matching installations and click **Установить** (Install). The installer is unsigned. It replaces the runner, adds a WPF helper and replaces the standalone VODKA launcher for shared profiles. Americas Launcher itself stays unchanged. Installation rollback is temporary. Keep your own copy of any settings you need to restore later.

The patch contains no game files, personal presets or proprietary runtime DLLs. It can reuse a supported, locally available model. The runner is a local release build without the upstream PGO training profile. Performance may vary.

[Search](#search-and-edit) · [Presets](#presets) · [F9](#performance-overlay) · [All sections](#settings-gallery) · [Source and checks](#source-and-checks)

The images below are UI renders with test data. Values are illustrative.


## Search and edit

Press **Ctrl+F** or click the field in the header. Each result shows its original section and uses the same controls as the full settings page. Clearing the query restores the section, selection and scroll position. Closing F10 retains the query for the current game session.

![F10 search results for DLSS with inline quality controls](previews/search.png)

| Find actions by assigned key | Search in Russian |
| --- | --- |
| ![Space key matches](previews/search-key.png) | ![Russian sprint search](previews/bindings.png) |

## Presets

In standalone VODKA, the patched launcher and F10 share profiles. Edits save automatically to the active profile. Use **Save as** before experimenting. While playing, switch profiles from F10. Some options take effect after restart. The UI theme and window position stay independent of the profile.

| Shared profiles | Stick response controls |
| --- | --- |
| ![F10 shared profiles](previews/profiles25-en.png) | ![Controller configuration](previews/controls25.png) |

### Americas Launcher

The manual preset menu lets you compare settings and restore selected differences.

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
| ![Detailed performance overlay](previews/performance.png) | ![Compact](previews/compact.png)<br><br>![Preparing shaders](previews/phase25-en.png)<br><br>![VRAM warning](previews/alert.png) |

### Cache and shader progress

| Cache check | Loading and compilation |
| --- | --- |
| ![Cache check](previews/cache25.png) | ![Two simultaneous stages](previews/phase25-1.png) |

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

The [runner diff](runner.patch) and [launcher diff](launcher.patch) apply to [skuza-oss/vodka at v0.7.7](https://github.com/skuza-oss/vodka/tree/6a4f304a73eb96a7ba3504a956ec93f4d6527614). The runner communicates with the [WPF overlay](ui/Panel.cs). [Search.cs](ui/Search.cs) handles search and [PerfPanel.cs](ui/PerfPanel.cs) draws performance information. The [installer](patch/Dual.cs) checks supported versions and uses in-memory rollback during installation.

Use a fresh build directory on Windows x64 with PowerShell 7, Git, Rust via rustup, MSVC with the Windows SDK and DXC, Node.js, pnpm 11, Python 3 and .NET Framework 4.8 with WPF. Run `./build.ps1` from the repository root. It fetches the pinned upstream tag if no baseline is present, applies both diffs, builds the two Rust programs, runs the overlay checks and packages `patch/Vodka Patch 0.7.7.exe`. The [source bundle](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.7.7/Vodka-Patch-0.7.7-source.zip) includes the upstream build sources. Cargo and pnpm dependencies may require network access.

Testing covers simulated profile exchange, menu rendering, switching presets, clean installation, upgrade and rollback on isolated Windows fixtures. Live gameplay and performance across GPUs have not been independently verified for this release.

VODKA is distributed under [GPL-3.0-or-later](LICENSE). See [Lucide](LICENSE-Lucide) for the UI icon license and [third-party notices](licenses) for bundled attributions.

