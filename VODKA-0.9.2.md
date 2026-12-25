# Vodka Patch 0.9.2

**[Скачать для Windows x64 · 22,8 МиБ](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2/Vodka-Patch-0.9.2.exe)** · [Страница выпуска и SHA-256](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/tag/v0.9.2) · [English](#installation)

Неофициальное меню для **[VODKA 0.9.2](https://vodka.build/)**. Это проект сообщества, не связанный с командой VODKA.

### Новое в 0.9.2

Откройте **F10 → Управление** и выберите **Клавиатура** или **Геймпад**. Через Ctrl+F можно найти и изменить параметр из любой группы. Чтобы перейти к переключателю без мыши, нажмите ↑ на первой строке, затем используйте ←, → и Enter.

- **Клавиатура → Плавный газ.** Время набора полного газа при удержании W в машине или лодке. Начните с 700 мс. «Выкл.» сразу даёт полный газ.
- **Геймпад.** В 11 группах доступны 42 действия, 34 настройки устройства и четыре настройки стиков. Для ходьбы, авто и мотоциклов, лодок, авиации и дронов есть отдельные раскладки. Выберите действие, откройте список и укажите кнопку. Если она занята, действия поменяются местами.
- **DualSense.** Настраиваются вибрация, адаптивные курки, световая панель, динамик и жесты. Возможности зависят от модели и подключения. Назначения DualSense Edge не проверялись на устройстве.
- **Профили.** Раскладки геймпада и его аппаратные настройки остаются на ПК. Настройки стиков по-прежнему входят в профиль. Сброс клавиатуры не сбрасывает стики. Старые профили без времени набора газа сохраняют текущее значение.

![Назначения для авто и мото](previews/driving92.png)

| Плавный газ | Выбор группы |
| --- | --- |
| ![Клавиатура](previews/keyboard92.png) | ![Группы геймпада](previews/groups92.png) |
| [Стики и вибрация](previews/haptics92.png) | [Динамик](previews/speaker92.png) · [Сенсор](previews/touch92.png) |

В [штатной VODKA 0.9.2](https://git.gtahub.st/skuza/vodka/releases/tag/v0.9.2) изменили работу ограничителя FPS. В лаунчере появились выбор монитора, отдельные профили модов и раздельные пресеты DLSS Super Resolution и Ray Reconstruction. Существующий кэш шейдеров сохраните.

### Из версии 0.9.1

- **F9** по-прежнему переключает полоску сверху, полоску снизу, подробную панель справа и скрытый режим. В **F10 → Экран → Режим панели FPS** доступны «Выкл.», «Компактный» и «Подробный». Обе полоски сохраняются как «Компактный», поэтому после перезапуска полоска появляется сверху.
- **F10 → DLSS и кадры → Отражения без фильтра**. На RTX выберите DLSS, включите реконструкцию лучей и новый эффект, затем перезапустите игру. Сравните отражения на воде и стекле ночью. Нагрузка на GPU может вырасти. Пока эффект работает, DLSS и реконструкция лучей заблокированы. Чтобы изменить их, отключите эффект и перезапустите игру.
- **F10 → Графика → Клавиша вида от первого лица**. Выбор «Выкл.» освобождает F7.
- **F10 → Интерфейс**. Назначение клавиши меню согласовано с лаунчером. Поддерживаются прежние пользовательские назначения. На геймпаде откройте меню сочетанием View + Menu или LB + Menu.

![Отражения без фильтра в F10](previews/raw91.png)

| Положение счётчика | Клавиша вида от первого лица |
| --- | --- |
| ![Режим панели FPS](previews/display91.png) | ![Параметр F7](previews/first91.png) |

### Если вы пропустили 0.9.0

В F10 доступны 14 новых параметров VODKA, в том числе восемь настроек DLSS 5 под NVIDIA Reflex. Введите название через **Ctrl+F**, чтобы изменить значение прямо в результатах поиска.

| Раздел F10 | Что попробовать | Когда ждать результат |
| --- | --- | --- |
| Экран | Плавная подача кадров и выбор клавиши панели FPS | Сразу |
| Графика | Коррекция желтизны | Сразу |
| Графика | Резкость текстур и анизотропная фильтрация 16× | После перезапуска |
| Свет и тени | Детальные отражения на воде и стекле | После перезапуска |
| DLSS и кадры | Проходы, стиль, сила эффекта, детализация, локальный контраст, детализация кожи, автомаска и модель | В игре при активном нейрорендеринге |
| Управление | Рыскание на LB/RB и полёт без цифрового блока | В полёте при включённых дополнительных действиях ПК |

Число проходов DLSS 5 регулирует обработку изображения. Множитель генерации кадров задаётся отдельно. Нейрорендеринг по умолчанию выключен и требует совместимой видеокарты, модели и активного масштабирования. Установщик не содержит моделей NVIDIA.

![Восемь настроек DLSS 5 ниже Reflex](previews/dlss90.png)

| Плавность и клавиша FPS | Текстуры и цвет |
| --- | --- |
| ![Экран](previews/screen90.png) | ![Графика](previews/graphics90.png) |

[Назначение клавиши FPS](previews/keys90.png) · [Управление полётом](previews/flight90.png) · [Изменения в самой VODKA](https://vodka.build/)

### Установка

1. Установите VODKA 0.9.2, откройте лаунчер и завершите начальную настройку. Для Americas Launcher сначала соберите раннер 0.9.2.
2. Закройте игру и лаунчеры. Скачайте EXE выше. Файл без цифровой подписи. Контрольная сумма опубликована в выпуске.
3. Запустите установщик, проверьте выбранные папки и нажмите **«Установить»**. Запускайте игру привычным способом.

**Что изменится.** Для VODKA установщик заменит лаунчер и ядро модифицированными версиями и добавит VodkaMenu.exe. Для Americas обновится только раннер с меню. При использовании обоих лаунчеров раскладка клавиатуры общая. При ошибке установки изменения откатываются. Постоянные резервные копии не создаются. Если нужен независимый откат, заранее сохраните свои настройки и профили.

**F10** открывает настройки, **Ctrl+F** ищет параметры и привязки клавиш. Изменения автоматически сохраняются в выбранном общем профиле VODKA. Для экспериментов сначала выберите **«Сохранить как…»**. Во время игры переключайте профиль из F10. В Americas остаётся ручное сохранение. Некоторые настройки вступают в силу после перезапуска.

**F9** переключает счётчик сверху, снизу, подробную панель справа и скрытый режим. **F11** управляет предупреждениями. Сохраните кэш шейдеров. При первом запуске дождитесь обновления графических конвейеров.

### Installation

[Download the Windows x64 installer](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2/Vodka-Patch-0.9.2.exe) for **VODKA v0.9.2 only**. Independent community release. The installer is in Russian. The settings menu supports English and Russian. Some F9 labels are still in Russian.

Configure the stock launcher first, or build the matching runner in Americas Launcher. Close the game and launchers, verify the release checksum and run the installer. Select the matching installations and click **Установить** (Install). The installer is unsigned. It replaces the runner, adds a WPF helper and replaces the standalone VODKA launcher for shared profiles. Americas Launcher itself stays unchanged. Installation rollback is temporary. Keep your own copy of any settings you need to restore later.

The patch contains no game files, personal presets or proprietary runtime DLLs. It can reuse a supported, locally available model. The runner is a local release build without the upstream PGO training profile. Performance may vary.

[Search](#search-and-edit) · [Presets](#presets) · [F9](#performance-overlay) · [All sections](#settings-gallery) · [Source and checks](#source-and-checks)

The images below are UI renders with test data. Some unchanged features are illustrated with earlier builds.

## New in 0.9.2

Open **F10 → Controls** and switch between **Keyboard** and **Gamepad**. From the first row, press Up to reach the selector, then use Left, Right and Enter. Ctrl+F searches across groups.

- **Gas ramp** controls how long W takes to reach full throttle in cars and boats. Try 700 ms or choose Off for immediate full throttle.
- **Gamepad** has 11 groups with 42 actions, 34 device settings and four stick controls. Select an action and choose a button from the list. VODKA swaps conflicting assignments. On-foot, driving, boat, aircraft and drone layouts can be edited separately.
- **DualSense** options include adaptive triggers, vibration, lighting, speaker routing and touchpad gestures. Support depends on the device and connection. DualSense Edge assignments have not been tested on hardware.
- **Profiles** keep controller mappings and device preferences local. Stick tuning stays in settings profiles. Loading older profiles without a gas ramp value preserves the existing setting. Mod profiles remain separate.

![Driving controls](previews/driving92en.png)

| Keyboard | On foot |
| --- | --- |
| ![Keyboard gas ramp](previews/keyboard92en.png) | ![On-foot actions](previews/pad92en.png) |
| [Sticks and haptics](previews/haptics92en.png) | [Speaker](previews/speaker92en.png) · [Touchpad](previews/touch92en.png) |

## Also included from 0.9.1

- The F9 cycle stays **top → bottom → detailed → hidden**. Both strips map to **Simple** in the profile. A saved Simple overlay starts at the top. Use **Display → Performance overlay** to select Off, Simple or Full.
- **DLSS & frames → Raw reflections** uses DLSS Ray Reconstruction on RTX. Enable DLSS and Ray Reconstruction first, then turn on Raw reflections and restart. While active, the two required settings stay locked. Disable the effect and restart to unlock them.
- Turn the first-person shortcut off in **Graphics** to free F7. The settings shortcut in **Interface** now works with launcher profiles and legacy key bindings. View + Menu and LB + Menu both open settings on a controller.

![Raw reflections](previews/raw91en.png)

| Performance overlay | First-person key |
| --- | --- |
| ![Display](previews/display91en.png) | ![Graphics](previews/first91en.png) |

## Also included from 0.9.0

Install [VODKA 0.9.2](https://vodka.build/) first. Keep the shader cache and let startup pipeline preparation finish.

- **Display** adds live frame pacing and a configurable performance overlay key. If that key conflicts with an existing menu shortcut, use F10 to open settings.
- **Graphics** adds texture sharpness, 16× anisotropic filtering and a live colour filter. **Light & shadows** adds full-detail reflections. Restart the game after changing texture sharpness, filtering or reflections.
- **DLSS & frames** adds eight live controls below Reflex. Passes, style, strength, detail, local tone, skin detail, auto mask and model variant affect neural rendering. The number of passes is independent of the frame generation multiplier.
- **Controls** includes aircraft bumper yaw, a layout for keyboards without a number pad and separate roll and fire bindings.

![Live DLSS 5 settings](previews/dlss90en.png)

| Texture controls | Flight controls |
| --- | --- |
| ![Texture controls](previews/graphics90en.png) | ![Flight controls](previews/flight90en.png) |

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
| ![Display](previews/display91.png) | ![HDR](previews/hdr.png) |
| **Graphics** | **DLSS and frame generation** |
| ![Graphics](previews/first91.png) | ![Upscaling](previews/raw91.png) |
| **Lighting and shadows** | **World and vehicles** |
| ![Lighting](previews/light.png) | ![World](previews/world.png) |
| **Controls** | **Key bindings** |
| ![Controls](previews/pad92.png) | ![Gamepad bindings](previews/driving92.png) |
| **Experimental** | **Maintenance** |
| ![Experiments](previews/experimental.png) | ![Maintenance](previews/maintenance.png) |
| **Interface** | |
| ![Interface](previews/interface.png) | |

## Source and checks

The [runner diff](runner.patch) and [launcher diff](launcher.patch) apply to [skuza-oss/vodka at v0.9.2](https://git.gtahub.st/skuza/vodka/src/commit/330ec3044bb28214297d22537148ecd81efd78fd). The runner communicates with the [WPF overlay](ui/Panel.cs). [Search.cs](ui/Search.cs) handles search and [PerfPanel.cs](ui/PerfPanel.cs) draws performance information. The [installer](patch/Dual.cs) checks supported versions and uses in-memory rollback during installation.

Use a fresh build directory on Windows x64 with PowerShell 7, Git, Rust via rustup, MSVC with the Windows SDK and DXC, Node.js, pnpm 11, Python 3 and .NET Framework 4.8 with WPF. Run `./build.ps1` from the repository root. It fetches the pinned upstream tag if no baseline is present, applies both diffs, builds the two Rust programs, runs the overlay checks and packages `patch/Vodka Patch 0.9.2.exe`. The [source bundle](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2/Vodka-Patch-0.9.2-source.zip) includes the upstream build sources. Cargo and pnpm dependencies may require network access.

Tests covered WPF rendering in both languages, profile exchange with the launcher, input handling, upgrades, repeat installation and rollback with a locked file in isolated Windows folders. We did not run a live gameplay session or measure FPS gains.

VODKA is distributed under [GPL-3.0-or-later](LICENSE). See [Lucide](LICENSE-Lucide) for the UI icon license and [third-party notices](licenses) for bundled attributions. The embedded static font instances are derived from [Manrope](ui/fonts/manrope-LICENSE.txt) and [Inter](ui/fonts/inter-LICENSE.txt) under the SIL Open Font License 1.1.
