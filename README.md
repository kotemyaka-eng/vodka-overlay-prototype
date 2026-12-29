# Vodka Patch 1.1.4

[Скачать для Windows x64](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v1.1.4/Vodka-Patch-1.1.4.exe) · [Исходники для сборки](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v1.1.4/Vodka-Patch-1.1.4-source.zip) · [SHA-256](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v1.1.4/SHA256SUMS.txt) · [English](#english)

Неофициальное оформление и внутриигровые панели для **Vodka Continued 1.1.4** и **Larp More Better 0.9.1**. Один установщик для одного или обоих лаунчеров. [История выпусков](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases).

> **Продолжаешь играть с нашими F9 и F10?** В Continued открой «Настройки → Графика → Рендерер» и выбери **Legacy**. Так теперь называется прежний Normal. У Native свой интерфейс. Патч не переключает рендерер за тебя.

![Лаунчер Vodka Continued](previews/continued-ru.png)

## Как установить

1. Установи совместимую версию нужного проекта или обнови её штатными средствами. Для Continued нужна полная стабильная версия 1.1.4 вместе с папкой native. При первом запуске укажи папку игры и закрой лаунчер. Если у тебя LMB 0.8.x, следуй [инструкции перехода LMB](https://github.com/larp-more-better/larp-more-better/releases/tag/v0.9.0).
2. Закрой игру и оба лаунчера. Запусти установщик патча и проверь отмеченные папки. При необходимости нажми «Папка…». При несовпадении версии установка в эту папку будет недоступна.
3. Если LMB 0.9.1 уже пропатчен версией 1.1.3, оставь его без изменений. При первой установке на LMB открой лаунчер и пройди «Первый запуск → Подготовить игру» (Native Setup). Готовые совместимые пакеты текстур .txp используются повторно. При первой подготовке полного набора понадобится около 65 ГБ свободного места. После 0.8.x потребуется подготовка шейдеров.
4. Запускай игру через соответствующий лаунчер. В режиме Legacy и в LMB доступны панели патча. **F9** переключает верхнюю полоску, нижнюю, подробную панель и скрытый режим. **F10** открывает настройки. **Ctrl+F** включает поиск.

Патч заменяет поддерживаемые исполняемые файлы. При ошибке записи выполняется откат. Постоянных резервных копий и отдельного деинсталлятора нет. Для возврата к штатному интерфейсу восстанови оригинальные программы из выпуска нужного проекта. Для LMB после этого снова запусти Native Setup. Очередное обновление самих лаунчеров может заменить патч.

## Что изменилось

**Vodka Continued 1.1.4.** Адаптированы навигация, выбор Native/Legacy, новые разделы сетевой игры и каналов обновлений Stable/Beta. «Что нового» содержит описание 1.1.4 на русском и английском языках. Сетевой мод в патч не входит. Установщик не включает его и не подключается к серверам.

В **Legacy** остаются наши F9/F10, профили, поиск и горячие клавиши. При включённой экспериментальной трассировке пути её отдельное меню доступно по F1. Для сохранённых раскладок добавлена проверка повреждённого блока назначений.

В **Native** при обычном запуске через лаунчер читается файл настроек патча Continued. Отдельный запуск Native сохраняет собственную конфигурацию. Оверлеи Native остаются штатными. При первом запуске после обновления может понадобиться повторная подготовка шейдеров. Не удаляй кэш вручную.

При наличии конфигурации патча она сохраняется. При первом импорте из двух существующих конфигураций предпочтение отдаётся стандартному файлу в AppData, затем переносному. Игра и настройки LMB остаются отдельно.

[Что нового в 1.1.4](previews/history-ru.png) · [English UI](previews/continued-en.png) · [Небольшое окно](previews/continued-small.png) · [F9](previews/continued-f9.png) · [F10](previews/continued-f10.png)

**LMB 0.9.1.** Компоненты сохранены из релиза патча 1.1.3. Переведён мастер Native Setup. Сохранены профили, темы, достижения и меню F9/F10. На этапе установки обновляются лаунчер и две библиотеки в tools для x86-64-v3 и Zen 5. Установщик не трогает созданный пользователем larp.exe, манифесты, сохранения и пакеты текстур. Преобразование локальных данных выполняет сам LMB. Старые EXE в bin, если они остались от 0.8.1, не используются для определения версии. Некоторые технические подсказки могут оставаться на английском.

![Подготовка игры в LMB](previews/lmb-native-setup-ru.png)

[Главная](previews/lmb-runtime-0.png) · [Экран](previews/lmb-runtime-2.png) · [Управление](previews/lmb-runtime-3.png) · [Что нового](previews/lmb-release-091-ru.png) · [F9](previews/lmb-f9.png) · [F10](previews/lmb-f10.png) · [Достижения](previews/lmb-achievements.png)

История «Что нового» содержит 8 выпусков Continued и 6 выпусков LMB на русском и английском языках. Кнопка «Оригинал» открывает страницу разработчиков. Для будущих версий автоматического перевода нет.

Снимки сделаны на тестовых данных. Игра и полная подготовка на пользовательских файлах не запускались. Изменение FPS не измерялось. В пакете нет файлов игры, готовых пакетов текстур, драйверов, моделей NVIDIA или личных профилей.

## English

Community UI patch for **Vodka Continued 1.1.4** and **LMB 0.9.1**, Windows x64. Update the original programs first, close both launchers and the game, then run the installer. Select one or both supported targets. The patch preserves existing user data. It does not keep permanent backups.

For **LMB**, users of patch 1.1.3 already have the same 0.9.1 components. If patching stock LMB for the first time, run **Native Setup → Prepare to Play**. This stage may be required again after changing the two runtime DLLs in tools. Existing matching .txp packs can be reused. LMB itself creates the local game executable. When reverting, restore the original package and repeat setup. For **Continued**, install the full 1.1.4 release including the native folder. Choose **Legacy** under Settings → Graphics → Renderer for the custom F9 and F10 panels. Hosted Native uses the patched launcher settings and its own overlays. Its first run may prepare shaders again.

[English setup](previews/lmb-native-setup-en.png) · [LMB release history](previews/lmb-release-091-en.png) · [Continued release history](previews/history-en.png)

The screenshots use test data. No live gameplay, conversion of user game files or GPU performance comparison was performed. Game files and third-party driver models are not included.

## Source and build

The native component is derived from Hustler by CoinTosser and contributors as integrated by the Continued team. The [hosted settings selection](continued/overlay/native/crates/hustler-pc/src/start.rs) is the only change in its native tree. The complete archive includes native/NOTICE.md, CREDITS.md, LICENSE and third-party notices under continued/build. The standard renderer is built without the upstream training profile. No FPS improvement is claimed.

- [Continued journal](continued/overlay/launcher/src/release-history.ts) · [Continued notes](continued/overlay/launcher/src/release-history.json)
- [LMB journal](lmb/overlay/launcher/apps/larp-launcher/src/gui/release_history.rs) · [LMB notes](lmb/overlay/launcher/apps/larp-launcher/src/release-history.json)

- [Continued UI](continued/overlay/launcher/src/continued.css) · [Profiles](continued/overlay/launcher/src-tauri/src/overlay_profiles.rs) · [F10 bridge](continued/overlay/crates/larp-hle/src/settings/menu/modern.rs) · [Windows panel](continued/ui)
- [LMB launcher](lmb/overlay/launcher/apps/larp-launcher/src/gui/paint.rs) · [F9 and F10](lmb/overlay/crates/larp-ingame-ui/src/amber.rs) · [Russian strings](lmb/overlay/launcher/locales/ru.json) · [Installer](installer)

The Git tree is a review overlay. Download the **complete source archive** from the release assets for a local build. Extract it to a short path such as `C:\vp`. Run `pwsh -File ./build-universal.ps1` from that directory with Rust 1.98.1 MSVC x64, Windows SDK with DXC, VS C++ Build Tools, .NET Framework 4.8, WebView2, Python 3, Node 22+ and pnpm installed. Dependency downloads require a network connection. The build fetches pinned FidelityFX source files and checks their hashes. The output is in `installer/`.

Based on [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued/releases/tag/vodka-continued-1.1.4) and [Larp More Better](https://github.com/larp-more-better/larp-more-better/tree/v0.9.1). See [GPL](LICENSE), [Lucide](LICENSE-Lucide) and the bundled font licences. LMB localization adapts [suckbus/LarpMoreBetter-zh-CN](https://github.com/suckbus/LarpMoreBetter-zh-CN) with machine-assisted translation and manual editing. The illustrated banner is separate from the code. No rights to third-party characters or trademarks are claimed. This project is unaffiliated with the original teams. Code and UI work were assisted by OpenAI Codex.
