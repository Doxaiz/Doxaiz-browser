# Doxaiz Browser

[![CI](https://github.com/Doxaiz/Doxaiz-browser/actions/workflows/ci.yml/badge.svg)](https://github.com/Doxaiz/Doxaiz-browser/actions/workflows/ci.yml)
[![Release](https://img.shields.io/badge/release-v0.2.2%20prerelease-orange.svg)](https://github.com/Doxaiz/Doxaiz-browser/releases/tag/v0.2.2)
[![License: EUPL-1.2](https://img.shields.io/badge/License-EUPL--1.2-blue.svg)](LICENSE)

Doxaiz — адаптация браузера на **Rust + CEF**, которая началась с upstream Magnetite `v0.0.26`. Техническая база зафиксирована; продуктовый ребрендинг и проверка релиза продолжаются. Подробности выбора основы — [`docs/upstream/adoption-decision.md`](docs/upstream/adoption-decision.md).

> **Статус: публичный prerelease `v0.2.2`, не стабильный браузер.**
> Релиз собран CI и доступен на [GitHub Releases](https://github.com/Doxaiz/Doxaiz-browser/releases/tag/v0.2.2). В нём есть известные ограничения: неподписанный installer, незавершённый ребрендинг, отсутствие ручного теста Windows 10 x64 и собственного канала обновлений. Сборка использует зафиксированный официальный CEF `156.0.31` (Chromium `156.0.8078.100`), предназначенный не включать встроенные H.264/AAC/HEVC software декодеры и H.264 encoder; реальный CI audit проверил архивы, layout и `CREDITS.html`, но нашёл codec-related native strings на всех платформах. Это не доказывает codec capability или отсутствие и не подтверждает intended omission. Это не юридическое или патентное заключение. Предыдущие prerelease `v0.2.1`, `v0.2.0` и `v0.1.0` остаются опубликованными без изменений. Не выдавайте адаптацию за готовый браузер или копию Яндекс Браузера.

## Быстрые ссылки

- [Текущий релиз `v0.2.2`](https://github.com/Doxaiz/Doxaiz-browser/releases/tag/v0.2.2)
- [Готовность и оставшиеся гейты](docs/development/readiness.md)
- [Статус official CEF audit](docs/development/official-cef-review.md)
- [Security delta Chromium для official CEF](docs/development/official-cef-security-delta.md)
- [Сборка и проверки](docs/development/building.md)
- [Процедура релиза](docs/development/release.md)
- [Лицензии, notices и выбор CEF/кодеков](docs/legal/license-compatibility.md)
- [Спецификации интерфейсов](docs/spec/README.md)
- [Политика безопасности](SECURITY.md)

## Готовность: ~58% к стабильному релизу

Оценка по 12 равнозначным направлениям: **6 выполнено, 2 частично, 4 не выполнено**. Частичное направление засчитывается как `0,5`:

```text
(6 + 2 × 0,5) / 12 × 100 ≈ 58%
```

Это плановая оценка оставшегося объёма работы, а не измерение качества кода. Подробный чек-лист и перечень подтверждений — [`docs/development/readiness.md`](docs/development/readiness.md).

### Уже реализовано

- upstream-база `v0.0.26` закреплена; базовые Rust/UI/dependency-проверки проходили в CI для опубликованного `v0.1.0`, а текущие CEF-изменения требуют отдельного CI;
- Doxaiz-идентичность частично внедрена: bundle/app IDs, изолированный каталог данных, имена архивов и installer;
- новая вкладка Doxaiz: поиск, часы/дата, быстрые ссылки, Tableau, настройка оформления и undo;
- локализационные ключи EN/RU заполнены (`2300/2300` для RU);
- `THIRD_PARTY_NOTICES.md` и генератор notices подключены к проверкам;
- тег `v*` запускает сборку Windows x64 и публикацию prerelease с ZIP, installer и `SHA256SUMS`.

### Что осталось

1. **Ребрендинг:** завершить внутренние имена `magnetite.exe`/`magnetite.dll`, ресурсы и оставшийся upstream-интерфейс.
2. **Оформление:** оболочка по умолчанию повторяет общую компоновку Яндекс Браузера — вкладки сверху, узкая панель инструментов справа, широкая «умная строка» и стартовый экран с Табло, — но своими иконками и без логотипов, материалов и закрытого кода Яндекс Браузера; вычитка деталей и ручная проверка продолжаются.
3. **Право и безопасность распространения:** для будущих сборок использовать зафиксированный официальный CEF `156.0.31` / Chromium `156.0.8078.100` (`scripts/cef-official.sh`), предназначенный не включать встроенные H.264/AAC/HEVC software декодеры и H.264 encoder; фактическое содержимое архива и `CREDITS.html` ещё нужно проверить. Завершить юридическую вычитку notices/source и ручные проверки кодеков, расширений и Wayland; официальный Chromium также старше текущей Magnetite-сборки, поэтому перед стабильным релизом нужно отдельно проверить исправления безопасности. Техническое решение не является юридическим или патентным clearance, а `v0.1.0` не пересобирается.
4. **Windows:** подписать installer и вручную проверить Windows 10 x64 — установку, обновление, удаление, профили, сайты и расширения.
5. **Обновления и sync:** решить и реализовать собственный канал обновлений и sync-сервер; сейчас они отключены.
6. **Другие платформы:** macOS signing/notarization и публичные Linux-пакеты не настроены; RPM/DEB приостановлены.

## Релиз

Версия берётся из `[workspace.package].version` корневого `Cargo.toml`; тег должен быть `v` + версия. После слияния в `main` и зелёного CI тег запускает [`.github/workflows/release.yml`](.github/workflows/release.yml).

Workflow проверяет код и UI, собирает Windows x64 на pinned официальном CEF и публикует **prerelease** с тремя ассетами:

- `Doxaiz-<version>-windows-x86_64.zip`;
- `Doxaiz-<version>-windows-x86_64-setup.exe`;
- `SHA256SUMS` с относительными именами файлов.

CI также проверяет Rust на macOS, Linux и Windows с обоими вариантами CEF — Magnetite и official; это не заменяет ручные проверки функций, зависящих от патчей. Installer не подписан, автообновление не настроено. Стабильным релизом проект не объявляется, пока не закрыты гейты из [`docs/development/readiness.md`](docs/development/readiness.md). Фактическая процедура и команды — [`docs/development/release.md`](docs/development/release.md).

## Проверки

```sh
scripts/test.sh fmt       # форматирование Rust
scripts/test.sh clippy    # линтинг Rust
scripts/test.sh test      # Rust-тесты
scripts/test.sh ui        # UI: unit-тесты, TypeScript и production build
scripts/test.sh deny      # cargo-deny, если установлен локально
scripts/test.sh notices   # актуальность THIRD_PARTY_NOTICES.md
```

Для полной проверки используйте `scripts/test.sh`; CI дополнительно запускает Rust на Windows, macOS и Linux с Magnetite CEF и official CEF. В этой рабочей среде нет `cargo`/`rustc`, поэтому локально здесь выполняются только UI-проверки; Rust-проверки нужно подтверждать в CI для изменений. Успешный CI не заменяет ручной тест Windows 10 x64 или проверки кодеков/расширений.

## Лицензия и upstream

Производная база распространяется по **EUPL-1.2**; сохраняются upstream copyright, third-party notices и corresponding-source обязательства. Технический выбор official CEF для будущих сборок не является юридической консультацией, патентным clearance или определением обязанностей распространения. Смотрите [`LICENSE`](LICENSE), [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md), [`docs/legal/license-compatibility.md`](docs/legal/license-compatibility.md), [`scripts/cef-official.sh`](scripts/cef-official.sh) и [`docs/upstream/adoption-decision.md`](docs/upstream/adoption-decision.md).

Архивный CEF-прототип Doxaiz сохранён в [`docs/prototype-history/`](docs/prototype-history/) как исторический материал; он не описывает функциональность текущего браузера.
