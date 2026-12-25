# Vodka Patch 0.9.2.3 + LMB 0.8.1

**[Windows x64 installer](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2.3/Vodka-Patch-0.9.2.3.exe)** · [Полные исходники / Full source](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2.3/Vodka-Patch-0.9.2.3-source.zip) · [SHA-256](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases/download/v0.9.2.3/SHA256SUMS.txt)

**LMB 0.8.1 · VODKA 0.9.2 · Windows x64**

Неофициальное обновление интерфейса для уже установленного раннера. В комплекте нет игры. Установщик без цифровой подписи.

## Что нового для LMB

- **Русский и английский интерфейс.** Переключатель RU/EN в шапке, шрифт Manrope с кириллицей и адаптивная ширина окна.
- **Оформление.** Шесть тем, свой цвет через палитру или HEX и предпросмотр F9/F10. Тема меняется и в открытых панелях. «Вернуть стандартную» восстанавливает «Графит».
- **F9** переключает компактную строку сверху, строку снизу, подробную панель справа и скрытый режим. В подробной панели есть график времени кадра и показатели редких просадок.
- **F10** открывает перемещаемое меню с поиском, настройками LMB и редактором клавиш. Параметры, требующие перезапуска, отмечены отдельно.
- **Профили.** Личные пресеты общие для LMB Launcher и F10. Выбранная консоль и рекомендация по объёму видеопамяти отмечаются отдельно. Тема хранится независимо от профиля.

При первом импорте из VODKA установщик переносит совместимые параметры и раскладку. Если найден профиль `Ультра_DLSS_5`, он выбирается первым. Параметры без прямого аналога указаны в `vp-import.txt`. Дальше пресеты LMB и VODKA хранятся отдельно.

## Установка

1. Закройте игру и лаунчеры. Сверьте SHA-256 скачанного EXE с файлом контрольных сумм.
2. Запустите установщик и отметьте нужные папки. Для LMB выберите папку с `larp-launcher.exe` и `bin`. Для Americas требуется уже собранная VODKA 0.9.2.
3. Нажмите «Установить». В LMB откройте **Оформление** под «Инструментами». Для смены темы во время игры разверните лаунчер и нажмите «Оформление» на экране запуска.

Установщик заменяет файлы выбранной поддерживаемой сборки. Откат при ошибке действует только во время установки. Постоянные резервные копии не создаются. Храните исходные файлы программы и собственные сохранения отдельно. Не обновляйте неизвестную сборку поверх патча без проверки совместимости.

## English

This unofficial release adds an optional interface for **Larp More Better 0.8.1** alongside the existing VODKA 0.9.2 and Americas targets. The new appearance controls apply to LMB. The VODKA payload is unchanged from 0.9.2.

- Switch between Russian and English. Choose one of six themes or enter a custom accent in HEX. The launcher and the in-game panels share the same preference.
- Press F9 to cycle through top, bottom, detailed and hidden. Press F10 for searchable settings, key bindings and personal profiles.
- During first installation, compatible VODKA profiles and keyboard settings are imported locally if present. Review `vp-import.txt` for differences. Later changes stay within each runner.

Close the game and launchers, verify the installer checksum, select your installed target and click **Установить**. The Windows installer is unsigned and uses Russian prompts. It replaces the supported launcher and runner files. Rollback is limited to the installation transaction. Keep your original distribution and saves safe.

**Verification.** Tested UI rendering at six window sizes, theme changes with both panels open in the offline renderer, profile round trips, upgrades, repeat installation and rollback on locked files. No live gameplay or physical Zen 5 hardware test was performed for this release. The screenshots use demo data.

## Скриншоты / Screenshots

![Русский интерфейс и предпросмотр темы LMB](previews/lmb/appearance.png)

[Графит](previews/lmb/graphite.png) · [Мята](previews/lmb/mint.png) · [Аметист](previews/lmb/lavender.png) · [Свой цвет / Custom accent](previews/lmb/custom-en.png) · [Главная / Home](previews/lmb/coral.png)

![F10 и подробный F9](previews/lmb/hud-and-settings.png)

![Компактный F9](previews/lmb/compact.png)

## Исходники / Source

Download the **full source ZIP** linked above for the complete build trees. GitHub’s automatically generated archives contain the tracked integration files only. See [LMB integration notes](lmb/README.md) for the UI, translations, test commands, credits and build instructions.

[Инструкция для VODKA 0.9.2 и Americas / VODKA guide](VODKA-0.9.2.md) · [История выпусков / Releases](https://github.com/kotemyaka-eng/vodka-overlay-prototype/releases) · [GPL](LICENSE)
