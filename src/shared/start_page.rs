//! A lightweight, self-contained new-tab page. It uses no remote assets or scripts.

use cef::{CefString, base64_encode};
use std::sync::OnceLock;

const START_PAGE_HTML: &str = r##"<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Новая вкладка — Doxaiz</title>
<style>
:root { color-scheme: dark; font-family: Inter, "Segoe UI", Arial, sans-serif; }
* { box-sizing: border-box; }
html, body { min-height: 100%; margin: 0; }
body {
  color: #f7f9ff;
  overflow-x: hidden;
  background:
    radial-gradient(ellipse at 18% 78%, rgba(54, 117, 196, .56), transparent 38%),
    radial-gradient(ellipse at 79% 65%, rgba(105, 61, 158, .42), transparent 34%),
    radial-gradient(ellipse at 50% 15%, rgba(57, 92, 166, .46), transparent 42%),
    linear-gradient(160deg, #10192e 0%, #142444 44%, #10101f 100%);
}
body::before {
  content: ""; position: fixed; inset: 0; pointer-events: none; opacity: .43;
  background:
    linear-gradient(174deg, transparent 63%, rgba(8, 13, 25, .72) 63.2%),
    linear-gradient(180deg, transparent 74%, #090d18 74.2%),
    repeating-linear-gradient(90deg, transparent 0 7%, rgba(13, 20, 35, .68) 7.2% 9%, transparent 9.2% 13%);
  mask-image: linear-gradient(to bottom, transparent 38%, black 84%);
}
main { position: relative; min-height: 100vh; padding: 26px 28px 36px; display: flex; flex-direction: column; align-items: center; }
.topline { width: min(1120px, 100%); display: flex; align-items: center; justify-content: space-between; color: rgba(239,244,255,.83); font-size: 14px; }
.brand { display: inline-flex; align-items: center; gap: 10px; font-weight: 700; letter-spacing: .2px; }
.brandmark { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 12px; color: #fff; background: linear-gradient(135deg, #74b7ff, #9174ff); box-shadow: 0 8px 24px rgba(73,126,245,.28); font-size: 18px; }
.build-tag { padding: 7px 11px; border: 1px solid rgba(255,255,255,.16); border-radius: 999px; background: rgba(14,20,36,.24); font-size: 12px; }
.content { width: min(920px, 100%); margin: clamp(58px, 12vh, 128px) auto 0; }
.greeting { margin: 0 0 9px 8px; color: rgba(239,244,255,.78); font-size: 14px; }
h1 { margin: 0 0 24px 8px; font-size: clamp(27px, 4vw, 42px); line-height: 1.12; letter-spacing: -.8px; font-weight: 650; }
.search { display: flex; align-items: center; gap: 13px; width: 100%; padding: 8px 10px 8px 20px; border: 1px solid rgba(255,255,255,.48); border-radius: 20px; background: rgba(248,250,255,.96); box-shadow: 0 18px 54px rgba(3,8,20,.29); }
.search-icon { color: #6d7893; font-size: 22px; }
.search input { flex: 1; min-width: 0; height: 44px; border: 0; outline: 0; color: #222a3d; background: transparent; font-size: 16px; }
.search input::placeholder { color: #8790a4; }
.search button { height: 42px; padding: 0 22px; border: 0; border-radius: 14px; color: #fff; background: linear-gradient(135deg,#577df4,#836cf3); font-weight: 650; font-size: 14px; cursor: pointer; }
.section-head { display: flex; align-items: center; justify-content: space-between; margin: 38px 8px 14px; }
.section-head h2 { margin: 0; font-size: 14px; font-weight: 600; color: rgba(246,248,255,.84); }
.section-head span { color: rgba(227,235,255,.55); font-size: 12px; }
.tiles { display: grid; grid-template-columns: repeat(5, minmax(105px, 1fr)); gap: 12px; }
.tile { min-height: 112px; padding: 16px 10px 13px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 11px; border: 1px solid rgba(255,255,255,.22); border-radius: 19px; color: #f7f8ff; text-decoration: none; background: rgba(248,250,255,.13); backdrop-filter: blur(14px); box-shadow: 0 8px 26px rgba(4,8,20,.12); transition: transform .16s ease, background .16s ease, border-color .16s ease; }
.tile:hover { transform: translateY(-3px); border-color: rgba(255,255,255,.47); background: rgba(248,250,255,.22); }
.tile-icon { width: 42px; height: 42px; display: grid; place-items: center; border-radius: 15px; background: linear-gradient(145deg, rgba(255,255,255,.28), rgba(255,255,255,.09)); color: #fff; font-size: 18px; font-weight: 700; }
.tile-name { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; }
.tip { margin: 25px 8px 0; color: rgba(233,239,255,.62); font-size: 12px; }
.footer { width: min(1120px, 100%); margin: auto 0 0; padding-top: 45px; display: flex; justify-content: space-between; color: rgba(225,233,255,.52); font-size: 11px; }
.footer a { color: inherit; text-decoration: none; }
@media (max-width: 720px) { main { padding: 18px 16px 24px; } .tiles { grid-template-columns: repeat(3, minmax(85px,1fr)); gap: 9px; } .tile { min-height: 94px; } .content { margin-top: 62px; } .search { border-radius: 16px; } .search button { padding: 0 14px; } }
@media (max-width: 430px) { .tiles { grid-template-columns: repeat(2, minmax(85px,1fr)); } .build-tag { display: none; } h1 { font-size: 28px; } }
</style>
</head>
<body>
<main>
  <header class="topline">
    <div class="brand"><span class="brandmark">D</span><span>Doxaiz</span></div>
    <span class="build-tag">Тестовая версия · поиск — Яндекс</span>
  </header>
  <section class="content">
    <p class="greeting">Всё нужное — рядом</p>
    <h1>Куда отправимся?</h1>
    <form class="search" action="https://yandex.ru/search/" method="get">
      <span class="search-icon" aria-hidden="true">⌕</span>
      <input name="text" type="search" autofocus autocomplete="off" placeholder="Поиск в интернете или адрес сайта" aria-label="Поиск в интернете">
      <button type="submit">Найти</button>
    </form>
    <div class="section-head"><h2>Быстрый доступ</h2><span>Избранные сайты</span></div>
    <nav class="tiles" aria-label="Быстрый доступ">
      <a class="tile" href="https://yandex.ru/"><span class="tile-icon">Я</span><span class="tile-name">Яндекс</span></a>
      <a class="tile" href="https://vk.com/"><span class="tile-icon">VK</span><span class="tile-name">ВКонтакте</span></a>
      <a class="tile" href="https://www.youtube.com/"><span class="tile-icon">▶</span><span class="tile-name">YouTube</span></a>
      <a class="tile" href="https://mail.yandex.ru/"><span class="tile-icon">✉</span><span class="tile-name">Почта</span></a>
      <a class="tile" href="https://gemini.google.com/"><span class="tile-icon">✧</span><span class="tile-name">Gemini</span></a>
      <a class="tile" href="https://github.com/"><span class="tile-icon">GH</span><span class="tile-name">GitHub</span></a>
      <a class="tile" href="https://www.notion.so/"><span class="tile-icon">N</span><span class="tile-name">Notion</span></a>
      <a class="tile" href="https://www.deepseek.com/"><span class="tile-icon">DS</span><span class="tile-name">DeepSeek</span></a>
      <a class="tile" href="https://www.ivi.ru/"><span class="tile-icon">ivi</span><span class="tile-name">Иви</span></a>
      <a class="tile" href="https://translate.yandex.ru/"><span class="tile-icon">文</span><span class="tile-name">Переводчик</span></a>
    </nav>
    <p class="tip">Введите адрес или запрос в строку браузера. Поиск по умолчанию использует Яндекс.</p>
  </section>
  <footer class="footer"><span>Doxaiz · экспериментальная сборка</span><a href="https://github.com/Doxaiz/Doxaiz-browser">О проекте</a></footer>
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
