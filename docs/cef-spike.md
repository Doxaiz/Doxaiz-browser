# Первый CEF spike через GitHub Actions

Этот workflow использует Windows runner GitHub, чтобы снять текущий блокер отсутствия Windows/Rust toolchain в рабочей среде.

- Workflow: `.github/workflows/cef-windows-spike.yml`.
- Workflow выполняет два раздельных задания: собирает upstream `cefsimple` и собственный **Doxaiz Rust/CEF runtime probe**. Ни один из них не является браузерным продуктом.
- Исходник probe в `src/` основан на `cefsimple` закреплённой ревизии `cef-rs`; открыт `about:blank` в минимальном окне CEF. Нет собственного UI, вкладок, адресной строки, профиля, расширений или blocker.
- Исходник cef-rs закреплён на commit `da1a10e485f12e3dd8af978bdfdfe1af0f850057` (версия API 158.1.0); действия GitHub также закреплены на ревизиях.
- Каждый job создаёт временный GitHub Actions artifact со сроком хранения 7 дней: `cefsimple-upstream-windows-x64-*` и `doxaiz-rust-cef-probe-windows-x64-*`. Это внутренние технические артефакты CI, не релиз и не установщик.
- Probe включает sandbox feature при сборке и smoke-запускается на `about:blank`; workflow не подтверждает фактическую изоляцию sandbox, запуск на Windows 10, совместимость расширений, UX/безопасность браузера или целевой расход ресурсов. Это отдельные проверки из [release readiness](release-readiness.md).

## Результаты (9 декабря 2026)

- Первый прогон [48357720190](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48357720190) успешно собрал upstream `cefsimple` за 12:45 и сформировал пакет.
- Прогон [48397451998](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48397451998) также завершился успешно: сборка, проверка наличия `cefsimple.exe`, запуск на `about:blank` и непрерывная работа процесса 10 секунд, затем загрузка временного артефакта (~203 MB; истекает 16 декабря 2026).
- Это проверено на runner `windows-2022`, **не** на Windows 10 x64 пользователя. Успешное включение compile-time sandbox feature и запуск процесса не доказывают, что sandbox фактически активен/корректно ограничивает дочерние процессы. Тест также ничего не говорит о Doxaiz UI, расширениях или использовании памяти.

## Как читать результат

1. Успешный workflow подтверждает лишь то, что закреплённый upstream-пример собирается и bundle tool формирует Windows x64 артефакт на runner.
2. Ошибку сборки сначала классифицировать: изменения upstream, Windows SDK/toolchain, недоступность загрузки CEF, либо регрессия Rust bindings. Не ослаблять sandbox и не переключать CEF на WebView2 ради зелёной проверки.
3. Если сборка проходит, следующий шаг — открыть временный артефакт на целевой Windows 10 x64 машине и отдельно проверить Chrome Runtime, процессы и sandbox. Доступность такого runner/артефакта не заменяет ручную проверку.
4. После этого следующим этапом будет собственный Views UI (сверху адресная строка/панель навигации и вкладки). Upstream `cefsimple` и текущий probe не следует выдавать за браузер проекта.
