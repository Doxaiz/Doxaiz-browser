# Первый CEF spike через GitHub Actions

Этот workflow использует Windows runner GitHub, чтобы снять текущий блокер отсутствия Windows/Rust toolchain в рабочей среде.

- Workflow: `.github/workflows/cef-windows-spike.yml`.
- Он собирает **upstream-пример `cefsimple` из `tauri-apps/cef-rs`**, не браузер Doxaiz.
- Исходник cef-rs закреплён на commit `da1a10e485f12e3dd8af978bdfdfe1af0f850057` (версия API 158.1.0); действия GitHub также закреплены на ревизиях.
- На GitHub Actions создаётся временный артефакт `cefsimple-upstream-windows-x64-*` со сроком хранения 7 дней. Это только технический spike, не релиз, не установщик Doxaiz и не рекомендация использовать его для повседневного браузинга.
- Workflow проверяет компиляцию и наличие бандла. Он **не** подтверждает запуск на Windows 10, активность sandbox в runtime, совместимость расширений, UX/безопасность Doxaiz или целевой расход ресурсов. Всё это остаётся отдельными проверками из [release readiness](release-readiness.md).

## Первый результат (9 декабря 2026)

GitHub Actions run [48357720190](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48357720190) завершился успешно за 12 минут 45 секунд. `cefsimple` собрался с upstream sandbox feature, bundle tool сформировал Windows x64 пакет, проверка `cefsimple.exe` прошла. Временный артефакт (~203 MB) доступен в run до 16 декабря 2026 года; это upstream sample, не Doxaiz. Такой результат подтверждает сборку примера, но не фактическое включение sandbox при запуске.

## Как читать результат

1. Успешный workflow подтверждает лишь то, что закреплённый upstream-пример собирается и bundle tool формирует Windows x64 артефакт на runner.
2. Ошибку сборки сначала классифицировать: изменения upstream, Windows SDK/toolchain, недоступность загрузки CEF, либо регрессия Rust bindings. Не ослаблять sandbox и не переключать CEF на WebView2 ради зелёной проверки.
3. Если сборка проходит, следующий шаг — открыть временный артефакт на целевой Windows 10 x64 машине и отдельно проверить Chrome Runtime, процессы и sandbox. Доступность такого runner/артефакта не заменяет ручную проверку.
4. После этого нужен собственный минимальный Doxaiz shell на Rust. Upstream `cefsimple` не следует выдавать за браузер проекта.
