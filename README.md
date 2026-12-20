# Vodka Patch 0.8.1.1

**[Скачать для Windows x64 · 20,1 МиБ](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.8.1.1/Vodka-Patch-0.8.1.1.exe)** · [Страница выпуска и SHA-256](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/tag/v0.8.1.1) · [English](#installation)

Неофициальное меню для **[VODKA 0.8.1](https://github.com/skuza-oss/vodka/releases/tag/v0.8.1)**. Это проект сообщества, не связанный с командой VODKA.

### Новое в 0.8.1.1

При 2560 × 1440 и масштабе 100% окно F10 занимает 902 × 722 пикселя. Названия разделов остались слева, сведения о ПК переехали под них. Для активных значений и разделов используется полупрозрачная подсветка. Подпись, отметка об изменении и кнопки получили отдельное место. Для длинных списков доступно раскрывающееся меню.

Подробный F9 справа стал ниже на 266 пикселей. В нём остались график за 12 секунд, подсказка о том, что ограничивает FPS, и показатели нагрузки и памяти.

Если уже установлен **Vodka Patch 0.8.1**, достаточно запустить новый установщик поверх него. В составе пакета изменился только VodkaMenu.exe. Номер 0.8.1.1 относится к патчу, версия самой VODKA остаётся 0.8.1.

[Сравнение с интерфейсом VODKA](COMPARISON.md) · [Что изменилось](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/tag/v0.8.1.1)

![F10 — графика и детализация текстур](previews/graphics.png)

![F9 — подробная панель](previews/full.png)

### Установка

1. Установите VODKA 0.8.1, откройте лаунчер и завершите начальную настройку. Для Americas Launcher сначала соберите раннер 0.8.1.
2. Закройте игру и лаунчеры. Скачайте EXE выше. Файл без цифровой подписи. Контрольная сумма опубликована в выпуске.
3. Запустите установщик, проверьте выбранные папки и нажмите **«Установить»**. Запускайте игру привычным способом.

**Что изменится.** Для VODKA установщик заменит лаунчер и ядро модифицированными версиями и добавит VodkaMenu.exe. Для Americas обновится только раннер с меню. При использовании обоих лаунчеров раскладка общая. При ошибке установки изменения откатываются. Постоянные резервные копии не создаются. Если нужен независимый откат, заранее сохраните свои настройки и профили.

**F10** открывает настройки, **Ctrl+F** ищет параметры и привязки клавиш. Изменения автоматически сохраняются в выбранном общем профиле VODKA. Для экспериментов сначала выберите **«Сохранить как…»**. Во время игры переключайте профиль из F10. В Americas остаётся ручное сохранение. Некоторые настройки вступают в силу после перезапуска.

**F9** переключает счётчик сверху, снизу, подробную панель справа и скрытый режим. **F11** управляет предупреждениями. При переходе с 0.7.7 возможна разовая подготовка шейдеров и конвейеров. Сохраните имеющийся кэш.

### Installation

[Download the Windows x64 installer](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.8.1.1/Vodka-Patch-0.8.1.1.exe) for **VODKA v0.8.1 only**. Independent community release. The installer is in Russian. The settings menu supports English and Russian. Some F9 labels are still in Russian.

Configure the stock launcher first, or build the matching runner in Americas Launcher. Close the game and launchers, verify the release checksum and run the installer. Select the matching installations and click **Установить** (Install). The installer is unsigned. It replaces the runner, adds a WPF helper and replaces the standalone VODKA launcher for shared profiles. Americas Launcher itself stays unchanged. Installation rollback is temporary. Keep your own copy of any settings you need to restore later.

The patch contains no game files, personal presets or proprietary runtime DLLs. It can reuse a supported, locally available model. The runner is a local release build without the upstream PGO training profile. Performance may vary.

[Search](#search-and-edit) · [Presets](#presets) · [F9](#performance-overlay) · [All sections](#settings-gallery) · [Source and checks](#source-and-checks)

The images below are UI renders with test data. Some unchanged features are illustrated with earlier builds.


## New in 0.8.1.1

This UI revision still targets VODKA 0.8.1. Run the new installer over Patch 0.8.1 with the game and launchers closed. Only VodkaMenu.exe changed in the payload. The runner and standalone launcher match the previous release.

F10 uses a smaller movable panel with a labeled sidebar, hardware details, embedded Manrope and Inter fonts and translucent selection highlights. Labels reserve room for the modified indicator. Longer sets of values open in a list. The detailed F9 panel fits the 12-second graph, limiting factor and four resource readings into 410 × 308 pixels.

[Compare the layouts at 1440p](COMPARISON.md) · [Release notes](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/tag/v0.8.1.1)

![Generation status](previews/dlss81-en.png)

## Search and edit

Press **Ctrl+F** or click the field in the header. Each result shows its original section and uses the same controls as the full settings page. Clearing the query restores the section, selection and scroll position. Closing F10 retains the query for the current game session.

![F10 search results for DLSS with inline quality controls](previews/search81.png)

| Find camera controls | Search in Russian |
| --- | --- |
| ![Camera search](previews/search-key.png) | ![Russian sprint search](previews/bindings.png) |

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
| ![Detailed performance overlay](previews/full.png) | ![Compact](previews/compact.png)<br><br>![Preparing shaders](previews/phase25-en.png)<br><br>![VRAM warning](previews/alert.png) |

### Cache and shader progress

| Cache check | Loading and compilation |
| --- | --- |
| ![Cache check](previews/cache25.png) | ![Two simultaneous stages](previews/phase25-1.png) |

## Settings gallery

| Display and video memory | HDR |
| --- | --- |
| ![Display](previews/limit81.png) | ![HDR](previews/hdr.png) |
| **Graphics** | **DLSS and frame generation** |
| ![Graphics](previews/graphics.png) | ![Upscaling](previews/dlss81.png) |
| **Lighting and shadows** | **World and vehicles** |
| ![Lighting](previews/light.png) | ![World](previews/world.png) |
| **Controls** | **Key bindings** |
| ![Controls](previews/controls.png) | ![Key bindings](previews/keys.png) |
| **Experimental** | **Maintenance** |
| ![Experiments](previews/experimental.png) | ![Maintenance](previews/maintenance.png) |
| **Interface** | |
| ![Interface](previews/interface.png) | |

## Source and checks

The [runner diff](runner.patch) and [launcher diff](launcher.patch) apply to [skuza-oss/vodka at v0.8.1](https://github.com/skuza-oss/vodka/tree/da4549a766325faecbd58d7c0b830b1614d2b44b). The runner communicates with the [WPF overlay](ui/Panel.cs). [Search.cs](ui/Search.cs) handles search and [PerfPanel.cs](ui/PerfPanel.cs) draws performance information. The [installer](patch/Dual.cs) checks supported versions and uses in-memory rollback during installation.

Use a fresh build directory on Windows x64 with PowerShell 7, Git, Rust via rustup, MSVC with the Windows SDK and DXC, Node.js, pnpm 11, Python 3 and .NET Framework 4.8 with WPF. Run `./build.ps1` from the repository root. It fetches the pinned upstream tag if no baseline is present, applies both diffs, builds the two Rust programs, runs the overlay checks and packages `patch/Vodka Patch 0.8.1.1.exe`. The [source bundle](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.8.1.1/Vodka-Patch-0.8.1.1-source.zip) includes the upstream build sources. Cargo and pnpm dependencies may require network access.

For this revision, tests covered WPF rendering, selection, search, shared profiles, HUD placement and upgrades from 0.8.1 in isolated Windows fixtures. We checked both launchers separately and together, repeat installation and rollback with a locked file. The images use sample data. We did not test a live game session or measure performance.

The release used the previous verified payload to preserve the exact runner and launcher. For this build path, prepare the build tree as above, run ui/panel-build.ps1, set VODKA_VERIFIED_081 to the path of the original 0.8.1 patch installer and run patch/patch-build.ps1. The packaging script checks its pinned SHA-256 and verifies the archive manifest. Leave that variable unset for a full source build.

VODKA is distributed under [GPL-3.0-or-later](LICENSE). See [Lucide](LICENSE-Lucide) for the UI icon license and [third-party notices](licenses) for bundled attributions. The embedded static font instances are derived from [Manrope](ui/fonts/manrope-LICENSE.txt) and [Inter](ui/fonts/inter-LICENSE.txt) under the SIL Open Font License 1.1.

