# Первый CEF spike через GitHub Actions

Этот workflow использует Windows runner GitHub, чтобы снять текущий блокер отсутствия Windows/Rust toolchain в рабочей среде.

- Workflow: `.github/workflows/cef-windows-spike.yml`.
- Workflow выполняет два раздельных задания: собирает upstream `cefsimple` и собственный **Doxaiz Rust/CEF runtime probe**. Ни один из них не является браузерным продуктом.
- Исходник probe в `src/` основан на `cefsimple` закреплённой ревизии `cef-rs`; добавлен минимальный собственный Views ряд навигации с адресным полем. Вкладок, профиля, поиска и расширений пока нет; ограничения описаны в [rust-ui-prototype](rust-ui-prototype.md).
- Исходник cef-rs закреплён на commit `da1a10e485f12e3dd8af978bdfdfe1af0f850057` (версия API 158.1.0); действия GitHub также закреплены на ревизиях.
- Upstream job сохраняет `cefsimple-upstream-windows-x64-*` на 7 дней; Doxaiz probe выполняет build и smoke-test, но **не загружает бинарный артефакт**. Так probe не становится распространяемой сборкой.
- Probe включает sandbox feature при сборке и smoke-запускается на `about:blank`; workflow не подтверждает фактическую изоляцию sandbox, запуск на Windows 10, совместимость расширений, UX/безопасность браузера или целевой расход ресурсов. Это отдельные проверки из [release readiness](release-readiness.md).

## Результаты (9 декабря 2026)

- Первый прогон [48357720190](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48357720190) успешно собрал upstream `cefsimple` за 12:45 и сформировал пакет.
- Run [48452900899](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48452900899) на коммите `019a11f` успешно собрал Doxaiz runtime probe в sandbox-конфигурации, проверил `doxaiz.exe` и `libcef.dll`, затем smoke-запустил его на `about:blank` на 10 секунд. Это первое подтверждение компиляции Doxaiz на Windows CI, но не Windows 10 тест и не подтверждение фактической работы sandbox.
- После удаления шага загрузки бинарника повторная проверка [48454661699](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48454661699) на актуальном коммите `3e0ab8f` тоже прошла: сборка, проверка файлов и 10-секундный smoke-запуск Doxaiz успешны; артефакт probe не загружался.
- Артефакты Doxaiz, созданные первым вариантом workflow, удалены. Публичного релиза или сохраняемой сборки Doxaiz нет.
- Прогон [48397451998](https://github.com/Doxaiz/Doxaiz-browser/actions/runs/48397451998) также завершился успешно: сборка, проверка наличия `cefsimple.exe`, запуск на `about:blank` и непрерывная работа процесса 10 секунд, затем загрузка временного артефакта (~203 MB; истекает 16 декабря 2026).
- Это проверено на runner `windows-2022`, **не** на Windows 10 x64 пользователя. Успешное включение compile-time sandbox feature и запуск процесса не доказывают, что sandbox фактически активен/корректно ограничивает дочерние процессы. Тест также ничего не говорит о Doxaiz UI, расширениях или использовании памяти.

## Как читать результат

1. Успешный workflow подтверждает лишь то, что закреплённый upstream-пример собирается и bundle tool формирует Windows x64 артефакт на runner.
2. Ошибку сборки сначала классифицировать: изменения upstream, Windows SDK/toolchain, недоступность загрузки CEF, либо регрессия Rust bindings. Не ослаблять sandbox и не переключать CEF на WebView2 ради зелёной проверки.
3. Если сборка проходит, следующий шаг — открыть временный артефакт на целевой Windows 10 x64 машине и отдельно проверить Chrome Runtime, процессы и sandbox. Доступность такого runner/артефакта не заменяет ручную проверку.
4. Следующая проверка — вручную открыть Views UI на Windows 10 x64 и проверить адресацию/back/forward/reload; затем исследовать верхнюю полосу и жизненный цикл нескольких вкладок. Upstream `cefsimple` и текущий один-view probe не следует выдавать за браузер проекта.
