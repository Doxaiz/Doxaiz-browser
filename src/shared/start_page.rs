//! A lightweight, self-contained Yandex-inspired new-tab page. It uses no remote assets or scripts.

use cef::{CefString, base64_encode};
use std::sync::OnceLock;

const START_PAGE_HTML: &str = r##"<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Новая вкладка · Doxaiz</title>
<style>
:root {
  color-scheme: light;
  --ink: #252a31;
  --muted: #737b86;
  --soft: #f2f4f6;
  --line: #e4e7eb;
  --paper: #fff;
  --yellow: #ffdb4d;
  --yellow-hover: #ffd633;
  --red: #f33f28;
}
* { box-sizing: border-box; }
html, body { min-height: 100%; }
body {
  margin: 0;
  color: var(--ink);
  font: 15px/1.45 "Segoe UI", Arial, sans-serif;
  background:
    radial-gradient(ellipse at 48% 16%, rgba(255, 255, 255, .96), rgba(255, 255, 255, 0) 52%),
    linear-gradient(180deg, #f7f8f9 0%, #eef1f4 100%);
}
main {
  min-height: 100vh;
  max-width: 1280px;
  margin: 0 auto;
  padding: 24px clamp(22px, 5vw, 68px) 20px;
  display: flex;
  flex-direction: column;
}
a { color: inherit; }
.topline { display: flex; align-items: center; justify-content: space-between; gap: 18px; }
.brand { display: flex; align-items: center; gap: 11px; text-decoration: none; }
.brandmark {
  display: grid; place-items: center; width: 38px; height: 38px; border-radius: 13px;
  color: #fff; background: linear-gradient(145deg, #ff6652, var(--red));
  box-shadow: 0 5px 15px rgba(243,63,40,.2); font-size: 20px; font-weight: 750;
}
.brand-name { font-size: 19px; font-weight: 700; letter-spacing: -.35px; }
.topnav { display: flex; align-items: center; gap: 21px; color: #626b75; font-size: 13px; }
.topnav a { text-decoration: none; }
.topnav a:hover { color: var(--ink); }
.test-badge { padding: 7px 11px; border: 1px solid var(--line); border-radius: 999px; background: rgba(255,255,255,.72); color: #6a717b; font-size: 11px; white-space: nowrap; }
.content { width: min(890px, 100%); margin: clamp(70px, 13vh, 132px) auto 0; }
.intro { margin: 0 0 19px 8px; color: var(--muted); font-size: 14px; }
h1 { margin: 0 0 28px 8px; font-size: clamp(29px, 4vw, 43px); line-height: 1.12; letter-spacing: -1.15px; font-weight: 650; }
.search-wrap { padding: 4px; border-radius: 20px; background: var(--yellow); box-shadow: 0 10px 30px rgba(95,83,31,.12); }
.search { min-height: 58px; display: flex; align-items: center; gap: 4px; padding: 3px 4px 3px 17px; border-radius: 17px; background: var(--paper); }
.search-icon { color: #8a929b; font-size: 23px; line-height: 1; user-select: none; }
.search input { flex: 1; min-width: 0; height: 48px; padding: 0 10px; border: 0; outline: 0; color: var(--ink); background: transparent; font: inherit; font-size: 16px; }
.search input::placeholder { color: #939aa3; }
.search button { height: 48px; min-width: 112px; padding: 0 22px; border: 0; border-radius: 14px; color: #252a31; background: var(--yellow); font: inherit; font-weight: 650; cursor: pointer; transition: background .15s ease, transform .15s ease; }
.search button:hover { background: var(--yellow-hover); }
.search button:active { transform: scale(.98); }
.search-hint { display: flex; justify-content: space-between; margin: 9px 10px 0; color: #818994; font-size: 11px; }
.section-head { display: flex; align-items: center; justify-content: space-between; margin: 42px 8px 15px; }
.section-head h2 { margin: 0; font-size: 15px; font-weight: 650; }
.section-head span { color: #8a929b; font-size: 12px; }
.tiles { display: grid; grid-template-columns: repeat(5, minmax(112px, 1fr)); gap: 12px; }
.tile {
  min-height: 102px; padding: 15px 12px 12px; display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 10px; border: 1px solid rgba(225,229,234,.9);
  border-radius: 17px; color: var(--ink); text-decoration: none; background: rgba(255,255,255,.88);
  box-shadow: 0 3px 11px rgba(26,38,53,.035); transition: transform .16s ease, box-shadow .16s ease, border-color .16s ease;
}
.tile:hover { transform: translateY(-2px); border-color: #d5dae0; box-shadow: 0 9px 20px rgba(26,38,53,.08); }
.tile-icon { width: 38px; height: 38px; display: grid; place-items: center; border: 1px solid rgba(20,30,45,.045); border-radius: 13px; background: var(--tile-bg, #f2f4f6); color: var(--tile-ink, #424a53); font-size: 14px; font-weight: 700; }
.tile-name { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #505861; font-size: 12px; }
.quick-note { margin: 18px 8px 0; color: #858d96; font-size: 12px; }
.footer { margin-top: auto; padding-top: 46px; display: flex; justify-content: space-between; gap: 16px; color: #969da5; font-size: 11px; }
.footer a { text-decoration: none; }
.footer a:hover { color: #525a64; }
@media (max-width: 760px) {
  main { padding: 18px 18px 16px; }
  .topnav { gap: 12px; }
  .test-badge { display: none; }
  .content { margin-top: 72px; }
  .tiles { grid-template-columns: repeat(3, minmax(88px, 1fr)); gap: 9px; }
  .tile { min-height: 91px; }
}
@media (max-width: 440px) {
  .topnav a:nth-child(n+3) { display: none; }
  .content { margin-top: 56px; }
  h1 { font-size: 29px; }
  .search button { min-width: 84px; padding: 0 13px; }
  .tiles { grid-template-columns: repeat(2, minmax(86px, 1fr)); }
}
</style>
</head>
<body>
<main>
  <header class="topline">
    <a class="brand" href="https://yandex.ru/" aria-label="Doxaiz — поиск Яндекса">
      <span class="brandmark" aria-hidden="true">D</span><span class="brand-name">Doxaiz</span>
    </a>
    <nav class="topnav" aria-label="Сервисы">
      <a href="https://yandex.ru/">Яндекс</a>
      <a href="https://mail.yandex.ru/">Почта</a>
      <a href="https://yandex.ru/maps/">Карты</a>
      <a href="https://www.youtube.com/">Видео</a>
      <span class="test-badge">Тестовая версия</span>
    </nav>
  </header>
  <section class="content">
    <p class="intro">Добро пожаловать в Doxaiz</p>
    <h1>Что будем искать?</h1>
    <div class="search-wrap">
      <form class="search" action="https://yandex.ru/search/" method="get">
        <span class="search-icon" aria-hidden="true">⌕</span>
        <input name="text" type="search" autofocus autocomplete="off" placeholder="Поиск в интернете или адрес сайта" aria-label="Поиск в Яндексе">
        <button type="submit">Найти</button>
      </form>
    </div>
    <div class="search-hint"><span>Поиск выполняется через Яндекс</span><span>Введите запрос или адрес сайта</span></div>
    <div class="section-head"><h2>Быстрый доступ</h2><span>Избранные сайты</span></div>
    <nav class="tiles" aria-label="Быстрый доступ">
      <a class="tile" href="https://yandex.ru/"><span class="tile-icon" style="--tile-bg:#fff0ed;--tile-ink:#ef3e27">Я</span><span class="tile-name">Яндекс</span></a>
      <a class="tile" href="https://mail.yandex.ru/"><span class="tile-icon" style="--tile-bg:#fff1e2;--tile-ink:#d87920">@</span><span class="tile-name">Почта</span></a>
      <a class="tile" href="https://yandex.ru/maps/"><span class="tile-icon" style="--tile-bg:#eaf5e9;--tile-ink:#308d50">↗</span><span class="tile-name">Карты</span></a>
      <a class="tile" href="https://www.youtube.com/"><span class="tile-icon" style="--tile-bg:#fff0ef;--tile-ink:#e52d27">▶</span><span class="tile-name">YouTube</span></a>
      <a class="tile" href="https://vk.com/"><span class="tile-icon" style="--tile-bg:#edf3ff;--tile-ink:#3977d5">VK</span><span class="tile-name">ВКонтакте</span></a>
      <a class="tile" href="https://translate.yandex.ru/"><span class="tile-icon" style="--tile-bg:#fff6db;--tile-ink:#a87900">文</span><span class="tile-name">Переводчик</span></a>
      <a class="tile" href="https://market.yandex.ru/"><span class="tile-icon" style="--tile-bg:#f0edff;--tile-ink:#6953c6">M</span><span class="tile-name">Маркет</span></a>
      <a class="tile" href="https://github.com/"><span class="tile-icon" style="--tile-bg:#eef0f2;--tile-ink:#303640">GH</span><span class="tile-name">GitHub</span></a>
      <a class="tile" href="https://www.ivi.ru/"><span class="tile-icon" style="--tile-bg:#f5edff;--tile-ink:#7a40be">ivi</span><span class="tile-name">Иви</span></a>
      <a class="tile" href="https://www.notion.so/"><span class="tile-icon" style="--tile-bg:#f0f1f2;--tile-ink:#33383d">N</span><span class="tile-name">Notion</span></a>
    </nav>
    <p class="quick-note">Эти ссылки заданы для тестовой сборки и пока не редактируются.</p>
  </section>
  <footer class="footer"><span>Doxaiz · браузерный прототип</span><a href="https://github.com/Doxaiz/Doxaiz-browser">О проекте</a></footer>
</main>
</body>
</html>"##;

static START_PAGE_URL: OnceLock<String> = OnceLock::new();

fn start_page_url() -> &'static str {
    START_PAGE_URL.get_or_init(|| {
        let encoded = CefString::from(&base64_encode(Some(START_PAGE_HTML.as_bytes()))).to_string();
        format!("data:text/html;charset=utf-8;base64,{encoded}")
    })
}

pub fn data_url() -> CefString {
    CefString::from(start_page_url())
}

pub fn is_start_page_url(url: &str) -> bool {
    url == start_page_url() || url.starts_with("data:text/html;charset=utf-8;base64,")
}

#[cfg(test)]
mod tests {
    use super::START_PAGE_HTML;

    #[test]
    fn yandex_inspired_start_page_uses_no_remote_assets_or_scripts() {
        assert!(START_PAGE_HTML.contains("action=\"https://yandex.ru/search/\""));
        assert!(START_PAGE_HTML.contains("name=\"text\""));
        assert!(START_PAGE_HTML.contains("Быстрый доступ"));
        assert!(START_PAGE_HTML.contains("--yellow: #ffdb4d"));
        assert!(!START_PAGE_HTML.contains("<script"));
        assert!(!START_PAGE_HTML.contains("<img"));
        assert!(!START_PAGE_HTML.contains("<link"));
    }
}
