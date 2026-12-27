# Vodka Patch 1.1.2.1

[Скачать для Windows x64](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v1.1.2.1/Vodka-Patch-1.1.2.1.exe) · [Исходники для сборки](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v1.1.2.1/Vodka-Patch-1.1.2.1-source.zip) · [SHA-256](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v1.1.2.1/SHA256SUMS.txt) · [English](#english)

Неофициальное оформление для **Vodka Continued 1.1.2** и **Larp More Better 0.8.1**. Выбери один лаунчер или оба. Установщик больше не предлагает оригинальную VODKA и Americas Launcher. [Предыдущие выпуски](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases) остались в истории.

## Что нового в 1.1.2.1

В шапке каждого лаунчера появилась кнопка **«Что нового»** рядом с RU/EN. Она открывает историю выпусков разработчиков с выбранной установленной версией. Для чтения встроенных материалов интернет не нужен.

![История выпусков Vodka Continued](previews/continued-news.png)

- **Continued** — шесть стабильных выпусков от 1.0.0 до 1.1.2.
- **LMB** — шесть выпусков от 0.6.0 до 0.9.1. В этом установщике поддерживается LMB **0.8.1**. Записи о 0.9.x доступны для чтения.
- В окне можно менять язык статьи, переходить к разделам и открывать первоисточник. Таблицы FPS показывают результаты разработчиков в указанных условиях.
- Если штатная проверка нашла более свежий стабильный выпуск, до появления перевода можно прочитать оригинал. Автоматического перевода нет.

[История LMB](previews/lmb-news.png) · [Пример замеров FPS](previews/lmb-tests.png) · [Главное окно Continued](previews/continued-ru.png)

## Установка

1. Открой совместимый лаунчер, выполни начальную настройку и закрой его вместе с игрой.
2. Запусти установщик и проверь отмеченные папки. Если путь не определился, нажми «Папка…». При несовпадении версии установка в эту папку будет недоступна.
3. Нажми «Установить». Запускай игру через выбранный лаунчер.

Файлы игры, модели NVIDIA и личные профили в EXE не входят. Патч заменяет исполняемые файлы выбранной сборки. Во время записи возможен откат при ошибке. Постоянной резервной копии и отдельного деинсталлятора нет. Для возврата к штатному интерфейсу восстанови оригинальные программы из выпуска соответствующего проекта. Обновление лаунчера может заменить патч.

## Возможности лаунчеров

**Vodka Continued.** Верхние вкладки, профиль и поиск видны сразу. Рядом с кнопками окна можно переключить RU/EN. В стандартном рендерере F9 переключает счётчик сверху, снизу, подробную панель справа и скрытый режим. В F10 есть поиск и синхронизация профилей с лаунчером. Экспериментальный Native запускает отдельную программу со своим меню.

При первой установке настройки и профили копируются локально в отдельную конфигурацию Continued. Приоритет у существующей конфигурации патча, затем у стандартной конфигурации лаунчера в AppData, затем у переносной. Сохранения и кэш остаются по прежним путям. Изменения в Continued и LMB не синхронизируются между лаунчерами.

[English UI](previews/continued-en.png) · [Маленькое окно](previews/continued-small.png) · [F9](previews/continued-f9.png) · [F10](previews/continued-f10.png)

**LMB.** Обновлены оформление настроек лаунчера, шрифты, переключатели, ползунки и график F9. Сохранились пользовательские темы и управление. С прошлого публичного выпуска добавлены достижения и статус DLSS 5 в F10. Исправлено зависание при поиске модели нейрорендеринга во время запуска Streamline. Нейрорендеринг остаётся экспериментальным. Если изображение пересвечено или цвета искажены, отключи его и перезапусти игру.

![Настройки LMB](previews/lmb-controls.png)

[Главная](previews/lmb-home.png) · [Графика](previews/lmb-settings.png) · [Экран](previews/lmb-launcher.png) · [F9](previews/lmb-f9.png) · [F10](previews/lmb-f10.png) · [Достижения](previews/lmb-achievements.png)

Снимки сделаны с тестовыми данными. Значения FPS и статусы оборудования приведены для примера. Испытания проведены на уровне программных тестов и установки в изолированных папках. Игровая производительность и работа всех GPU не проверены. Для сборки Continued не использовался профиль оптимизации PGO разработчиков.

## English

Community UI patch for **Vodka Continued 1.1.2** and **LMB 0.8.1** on Windows x64. Close the game and launchers, run the installer, review the selected folders, then install. Only supported builds are accepted. To revert, restore the original executables from the corresponding upstream release. Save data and shader caches remain in place. The installer does not keep permanent backups.

Continued adds a RU/EN shortcut, a compact settings view and shared launcher/F10 profiles. Custom overlays target its standard renderer. Native uses a separate executable. LMB keeps its controls and telemetry with a refreshed appearance. Hardware values in screenshots are examples. No gameplay or performance claims are made.

**What’s new in 1.1.2.1.** Both launchers now have a release journal next to RU/EN. Six stable releases per project are included in English and Russian. Switch languages inside the journal, jump to a topic, or check the original announcement. The installed version opens first. LMB 0.9.x entries are for reference only. The installer targets LMB 0.8.1.

## Source and build

- [Continued journal](continued/overlay/launcher/src/release-history.ts) · [Continued notes](continued/overlay/launcher/src/release-history.json)
- [LMB journal](lmb/overlay/launcher/apps/larp-launcher/src/gui/release_history.rs) · [LMB notes](lmb/overlay/launcher/apps/larp-launcher/src/release-history.json)

- [Continued UI](continued/overlay/launcher/src/continued.css) · [Profiles](continued/overlay/launcher/src-tauri/src/overlay_profiles.rs) · [F10 bridge](continued/overlay/crates/larp-hle/src/settings/menu/modern.rs) · [Windows panel](continued/ui)
- [LMB launcher](lmb/overlay/launcher/apps/larp-launcher/src/gui/paint.rs) · [F9 and F10](lmb/overlay/crates/larp-ingame-ui/src/amber.rs) · [Russian strings](lmb/overlay/launcher/locales/ru.json) · [Installer](installer)

The Git tree is a review overlay. Download the **complete source archive** from the release assets for a local build. Extract it to a short path such as `C:\vp`. Run `pwsh -File ./build-universal.ps1` from that directory with Rust 1.98.1 MSVC x64, Windows SDK with DXC, VS C++ Build Tools, .NET Framework 4.8, WebView2, Python 3, Node 22+ and pnpm installed. Dependency downloads require a network connection. The build fetches pinned FidelityFX source files and checks their hashes. The output is in `installer/`.

Based on [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued/releases/tag/vodka-continued-1.1.2) and [Larp More Better](https://github.com/larp-more-better/larp-more-better/tree/v0.8.1). See [GPL](LICENSE), [Lucide](LICENSE-Lucide) and the bundled font licences. LMB localization adapts [suckbus/LarpMoreBetter-zh-CN](https://github.com/suckbus/LarpMoreBetter-zh-CN) with machine-assisted translation and manual editing. The illustrated banner is separate from the code. No rights to third-party characters or trademarks are claimed. This project is unaffiliated with the original teams. Code and UI work were assisted by OpenAI Codex.
