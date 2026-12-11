//! Minimal native CEF Views shell with a top tab strip and navigation row.

use cef::*;
use std::sync::{Arc, Mutex, Weak};

const COLOR_CHROME_BG: u32 = 0xFFF2F3F5;
const COLOR_TAB_ACTIVE: u32 = 0xFFFFFFFF;
const COLOR_TAB_IDLE: u32 = 0xFFE5E7EB;
const COLOR_TOOLBAR: u32 = 0xFFFFFFFF;
const COLOR_FIELD: u32 = 0xFFF4F5F7;
const COLOR_BOOKMARKS: u32 = 0xFFFFFFFF;
const COLOR_SIDEBAR: u32 = 0xFFF7F8FA;
const COLOR_BUTTON: u32 = 0xFFF0F1F3;
const COLOR_ACCENT: u32 = 0xFFFFCC00;
const COLOR_TEXT: u32 = 0xFF252A31;
const COLOR_MUTED: u32 = 0xFF6B7280;

#[derive(Clone, Copy)]
enum NavigationAction {
    Back,
    Forward,
    Reload,
    Home,
    ZoomIn,
    ZoomOut,
    ResetZoom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZoomAction {
    In,
    Out,
    Reset,
}

#[derive(Clone, Copy)]
enum FindAction {
    Previous,
    Next,
    Close,
}

fn navigation_availability(can_go_back: i32, can_go_forward: i32) -> (bool, bool) {
    (can_go_back != 0, can_go_forward != 0)
}

fn next_zoom_level(current: f64, action: ZoomAction) -> f64 {
    match action {
        ZoomAction::In => (current + 1.0).clamp(-10.0, 10.0),
        ZoomAction::Out => (current - 1.0).clamp(-10.0, 10.0),
        ZoomAction::Reset => 0.0,
    }
}

fn apply_zoom(browser: &Browser, action: ZoomAction) {
    if let Some(host) = browser.host() {
        host.set_zoom_level(next_zoom_level(host.zoom_level(), action));
    }
}

struct BrowserTab {
    key: u64,
    view: BrowserView,
    button: LabelButton,
    close_button: LabelButton,
    id: Option<i32>,
    url: String,
    title: Option<String>,
    is_loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
}

struct BookmarkButtons {
    url: String,
    toolbar_button: Option<LabelButton>,
    sidebar_button: LabelButton,
}

/// UI-thread-owned state for the browser window. CEF delegates keep only Weak references to avoid
/// a cycle between the views, their delegates, and this controller.
pub struct TabState {
    tab_strip: Panel,
    tab_strip_layout: BoxLayout,
    sidebar_panel: Panel,
    sidebar_scroll_view: ScrollView,
    sidebar_visible: bool,
    bookmarks_bar: Panel,
    bookmarks: Vec<super::bookmarks::Bookmark>,
    bookmark_buttons: Vec<BookmarkButtons>,
    bookmark_toggle_button: Option<LabelButton>,
    back_button: Option<LabelButton>,
    forward_button: Option<LabelButton>,
    reload_button: Option<LabelButton>,
    find_panel: Panel,
    find_visible: bool,
    find_field: Option<Textfield>,
    content_panel: Panel,
    tabs: Vec<BrowserTab>,
    next_tab_key: u64,
    active_index: usize,
    address_bar: Option<Textfield>,
    runtime_style: RuntimeStyle,
}

impl TabState {
    fn active_browser(&self) -> Option<Browser> {
        self.tabs.get(self.active_index)?.view.browser()
    }

    pub fn browsers(&self) -> Vec<Browser> {
        self.tabs
            .iter()
            .filter_map(|tab| tab.view.browser())
            .collect()
    }

    pub fn register_browser(&mut self, browser: &Browser) {
        let identifier = browser.identifier();
        if let Some(tab) = self.tabs.iter_mut().find(|tab| {
            tab.view
                .browser()
                .is_some_and(|tab_browser| tab_browser.identifier() == identifier)
        }) {
            tab.id = Some(identifier);
        }
    }

    pub fn update_address(&mut self, browser_id: i32, url: &str) {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == Some(browser_id)) else {
            return;
        };
        self.tabs[index].url = url.to_owned();
        self.refresh_bookmark_toggle();
        super::diagnostics::record(
            "navigation.address_changed",
            &format!(
                "browser_id={} origin={}",
                browser_id,
                super::diagnostics::url_origin(url)
            ),
        );
        if index == self.active_index {
            if let Some(address_bar) = self.address_bar.as_ref() {
                let display = display_address(url);
                let display = CefString::from(display);
                address_bar.set_text(Some(&display));
            }
        }
    }

    pub fn update_title(&mut self, browser_id: i32, title: &str) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == Some(browser_id)) else {
            return false;
        };
        self.tabs[index].title = Some(title.to_owned());
        self.refresh_tab_labels();
        index == self.active_index
    }

    pub fn update_loading(
        &mut self,
        browser_id: i32,
        is_loading: bool,
        can_go_back: i32,
        can_go_forward: i32,
    ) {
        let (can_go_back, can_go_forward) = navigation_availability(can_go_back, can_go_forward);
        let Some(index) = self.tabs.iter().position(|tab| tab.id == Some(browser_id)) else {
            return;
        };
        let loading_changed = self.tabs[index].is_loading != is_loading;
        let navigation_changed = self.tabs[index].can_go_back != can_go_back
            || self.tabs[index].can_go_forward != can_go_forward;
        if !loading_changed && !navigation_changed {
            return;
        }
        self.tabs[index].is_loading = is_loading;
        self.tabs[index].can_go_back = can_go_back;
        self.tabs[index].can_go_forward = can_go_forward;
        if loading_changed {
            self.refresh_tab_labels();
        }
        if index == self.active_index {
            self.refresh_reload_button();
            self.refresh_navigation_buttons();
        }
    }

    pub fn remove_browser(&mut self, browser_id: i32) {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == Some(browser_id)) else {
            return;
        };
        let tab = self.tabs.remove(index);
        let mut tab_view = View::from(&tab.view);
        self.content_panel.remove_child_view(Some(&mut tab_view));
        let mut tab_button = View::from(&tab.button);
        self.tab_strip.remove_child_view(Some(&mut tab_button));
        let mut close_button = View::from(&tab.close_button);
        self.tab_strip.remove_child_view(Some(&mut close_button));
        if self.tabs.is_empty() {
            self.active_index = 0;
            self.refresh_bookmark_toggle();
            self.refresh_reload_button();
            self.refresh_navigation_buttons();
            return;
        }
        if index < self.active_index {
            self.active_index -= 1;
        } else if self.active_index >= self.tabs.len() {
            self.active_index = self.tabs.len() - 1;
        }
        self.select_tab(self.active_index);
    }

    fn select_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.active_index = index;
        if let Some(tab) = self.tabs.get(index) {
            super::diagnostics::record(
                "tab.selected",
                &format!("key={} index={}", tab.key, index),
            );
        }
        for (tab_index, tab) in self.tabs.iter().enumerate() {
            tab.view
                .set_visible(if tab_index == index { 1 } else { 0 });
        }
        self.refresh_tab_labels();
        if let (Some(address_bar), Some(tab)) = (self.address_bar.as_ref(), self.tabs.get(index)) {
            let display = CefString::from(display_address(&tab.url));
            address_bar.set_text(Some(&display));
        }
        self.refresh_bookmark_toggle();
        self.refresh_reload_button();
        self.refresh_navigation_buttons();
    }

    fn select_tab_key(&mut self, key: u64) {
        if let Some(index) = self.tabs.iter().position(|tab| tab.key == key) {
            self.select_tab(index);
        }
    }

    fn refresh_tab_labels(&self) {
        for (index, tab) in self.tabs.iter().enumerate() {
            let label_text = display_tab_label(tab.title.as_deref(), tab.is_loading);
            let label = CefString::from(label_text.as_str());
            let is_active = index == self.active_index;
            tab.button.set_text(Some(&label));
            let background = if is_active {
                COLOR_TAB_ACTIVE
            } else {
                COLOR_TAB_IDLE
            };
            tab.button.set_background_color(background);
            tab.button.set_enabled_text_colors(COLOR_TEXT);
            tab.close_button.set_background_color(background);
            tab.close_button.set_enabled_text_colors(COLOR_MUTED);
        }
    }

    fn refresh_bookmark_toggle(&self) {
        let Some(button) = self.bookmark_toggle_button.as_ref() else {
            return;
        };
        let active_url = self.tabs.get(self.active_index).map(|tab| tab.url.as_str());
        let is_saved = active_url.is_some_and(|url| {
            self.bookmarks
                .iter()
                .any(|bookmark| bookmark.url == url)
        });
        let label = CefString::from(if is_saved { "★" } else { "☆" });
        button.set_text(Some(&label));
        button.set_background_color(if is_saved { COLOR_ACCENT } else { COLOR_BUTTON });
        button.set_enabled_text_colors(COLOR_TEXT);
    }

    fn refresh_navigation_buttons(&self) {
        let (can_go_back, can_go_forward) = self
            .tabs
            .get(self.active_index)
            .map(|tab| (tab.can_go_back, tab.can_go_forward))
            .unwrap_or((false, false));
        if let Some(button) = self.back_button.as_ref() {
            button.set_enabled(if can_go_back { 1 } else { 0 });
        }
        if let Some(button) = self.forward_button.as_ref() {
            button.set_enabled(if can_go_forward { 1 } else { 0 });
        }
    }

    fn refresh_reload_button(&self) {
        let Some(button) = self.reload_button.as_ref() else {
            return;
        };
        let is_loading = self
            .tabs
            .get(self.active_index)
            .is_some_and(|tab| tab.is_loading);
        let label = CefString::from(if is_loading { "×" } else { "⟳" });
        button.set_text(Some(&label));
    }

    fn show_find(&mut self) {
        self.find_visible = true;
        self.find_panel.set_visible(1);
        if let Some(field) = self.find_field.as_ref() {
            field.request_focus();
            field.select_all(0);
        }
    }

    fn close_find(&mut self) {
        self.find_visible = false;
        self.find_panel.set_visible(0);
        if let Some(browser) = self.active_browser().and_then(|browser| browser.host()) {
            browser.stop_finding(1);
        }
    }

    fn find_active(&self, forward: bool, find_next: bool) {
        let Some(search_field) = self.find_field.as_ref() else {
            return;
        };
        let Some(host) = self.active_browser().and_then(|browser| browser.host()) else {
            return;
        };
        let search_text = CefString::from(&search_field.text());
        if search_text.to_string().trim().is_empty() {
            host.stop_finding(1);
            return;
        }
        host.find(
            Some(&search_text),
            if forward { 1 } else { 0 },
            0,
            if find_next { 1 } else { 0 },
        );
    }
}

fn display_tab_label(title: Option<&str>, is_loading: bool) -> String {
    let title = title
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .unwrap_or("Новая вкладка");
    let title = title
        .chars()
        .map(|character| if character.is_control() { ' ' } else { character })
        .take(64)
        .collect::<String>();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = if title.is_empty() {
        "Новая вкладка".to_owned()
    } else {
        title
    };
    if is_loading {
        format!("… {title}")
    } else {
        title
    }
}

wrap_browser_view_delegate! {
    struct ShellBrowserViewDelegate {
        runtime_style: RuntimeStyle,
    }

    impl ViewDelegate {}

    impl BrowserViewDelegate {
        fn on_popup_browser_view_created(
            &self,
            _browser_view: Option<&mut BrowserView>,
            _popup_browser_view: Option<&mut BrowserView>,
            _is_devtools: i32,
        ) -> i32 {
            // Let CEF use its default popup handling until Doxaiz has a multi-window manager.
            0
        }

        fn browser_runtime_style(&self) -> RuntimeStyle {
            self.runtime_style
        }
    }
}

wrap_panel_delegate! {
    struct SidebarPanelDelegate {}

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 220,
                height: 17_000,
            }
        }
    }

    impl PanelDelegate {}
}

wrap_panel_delegate! {
    struct ChromeRowPanelDelegate {
        height: i32,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 960,
                height: self.height,
            }
        }
    }

    impl PanelDelegate {}
}

fn style_button(button: &LabelButton, background: u32, foreground: u32, font: &str) {
    button.set_background_color(background);
    button.set_enabled_text_colors(foreground);
    let font = CefString::from(font);
    button.set_font_list(Some(&font));
}

wrap_button_delegate! {
    struct SidebarButtonDelegate {
        state: Weak<Mutex<TabState>>,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            if let Ok(mut state) = state.lock() {
                state.sidebar_visible = !state.sidebar_visible;
                state
                    .sidebar_scroll_view
                    .set_visible(if state.sidebar_visible { 1 } else { 0 });
            }
        }
    }
}

wrap_button_delegate! {
    struct NavigationButtonDelegate {
        state: Weak<Mutex<TabState>>,
        action: NavigationAction,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            let browser = state.lock().ok().and_then(|state| state.active_browser());
            let Some(browser) = browser else {
                return;
            };
            match self.action {
                NavigationAction::Back => browser.go_back(),
                NavigationAction::Forward => browser.go_forward(),
                NavigationAction::Reload => {
                    if browser.is_loading() != 0 {
                        browser.stop_load();
                    } else {
                        browser.reload();
                    }
                }
                NavigationAction::Home => {
                    let url = super::start_page::data_url();
                    if let Some(frame) = browser.main_frame() {
                        frame.load_url(Some(&url));
                    }
                }
                NavigationAction::ZoomIn => apply_zoom(&browser, ZoomAction::In),
                NavigationAction::ZoomOut => apply_zoom(&browser, ZoomAction::Out),
                NavigationAction::ResetZoom => apply_zoom(&browser, ZoomAction::Reset),
            }
        }
    }
}

wrap_button_delegate! {
    struct GoButtonDelegate {
        state: Weak<Mutex<TabState>>,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            let address = state
                .lock()
                .ok()
                .and_then(|state| {
                    state
                        .address_bar
                        .as_ref()
                        .map(|field| CefString::from(&field.text()).to_string())
                });
            if let Some(address) = address {
                navigate_address(&state, &address);
            }
        }
    }
}

wrap_button_delegate! {
    struct BookmarkButtonDelegate {
        state: Weak<Mutex<TabState>>,
        url: String,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            let browser = state.lock().ok().and_then(|state| state.active_browser());
            let Some(browser) = browser else {
                return;
            };
            if let Some(frame) = browser.main_frame() {
                let url = CefString::from(self.url.as_str());
                super::diagnostics::record(
                    "bookmark.opened",
                    &format!(
                        "browser_id={} origin={}",
                        browser.identifier(),
                        super::diagnostics::url_origin(&self.url)
                    ),
                );
                frame.load_url(Some(&url));
            }
        }
    }
}

wrap_button_delegate! {
    struct BookmarkToggleButtonDelegate {
        state: Weak<Mutex<TabState>>,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            if let Some(state) = self.state.upgrade() {
                toggle_active_bookmark(&state);
            }
        }
    }
}

wrap_button_delegate! {
    struct TabButtonDelegate {
        state: Weak<Mutex<TabState>>,
        key: u64,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            if let Ok(mut state) = state.lock() {
                state.select_tab_key(self.key);
            }
        }
    }
}

wrap_button_delegate! {
    struct CloseTabButtonDelegate {
        state: Weak<Mutex<TabState>>,
        key: u64,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            close_tab(&state, self.key);
        }
    }
}

wrap_button_delegate! {
    struct NewTabButtonDelegate {
        state: Weak<Mutex<TabState>>,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            open_new_tab(&state);
        }
    }
}

wrap_textfield_delegate! {
    struct AddressBarDelegate {
        state: Weak<Mutex<TabState>>,
    }

    impl ViewDelegate {}

    impl TextfieldDelegate {
        fn on_key_event(
            &self,
            textfield: Option<&mut Textfield>,
            event: Option<&KeyEvent>,
        ) -> i32 {
            let (Some(textfield), Some(event)) = (textfield, event) else {
                return 0;
            };
            if event.type_.get_raw() != KeyEventType::KEYUP.get_raw()
                || event.windows_key_code != 13
            {
                return 0;
            }
            let address = CefString::from(&textfield.text()).to_string();
            if let Some(state) = self.state.upgrade() {
                navigate_address(&state, &address);
            }
            1
        }
    }
}

wrap_textfield_delegate! {
    struct FindBarTextfieldDelegate {
        state: Weak<Mutex<TabState>>,
    }

    impl ViewDelegate {}

    impl TextfieldDelegate {
        fn on_key_event(
            &self,
            _textfield: Option<&mut Textfield>,
            event: Option<&KeyEvent>,
        ) -> i32 {
            let Some(event) = event else {
                return 0;
            };
            if event.type_.get_raw() != KeyEventType::KEYUP.get_raw()
                || event.windows_key_code != 13
            {
                return 0;
            }
            if let Some(state) = self.state.upgrade() {
                if let Ok(state) = state.lock() {
                    state.find_active(true, true);
                }
            }
            1
        }
    }
}

wrap_button_delegate! {
    struct FindButtonDelegate {
        state: Weak<Mutex<TabState>>,
        action: FindAction,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(state) = self.state.upgrade() else {
                return;
            };
            let Ok(mut state) = state.lock() else {
                return;
            };
            match self.action {
                FindAction::Previous => state.find_active(false, true),
                FindAction::Next => state.find_active(true, true),
                FindAction::Close => state.close_find(),
            }
        }
    }
}

fn add_find_button(
    toolbar: &mut Panel,
    state: &Arc<Mutex<TabState>>,
    label: &str,
    action: FindAction,
) {
    let mut delegate = FindButtonDelegate::new(Arc::downgrade(state), action);
    let label = CefString::from(label);
    let Some(button) = label_button_create(Some(&mut delegate), Some(&label)) else {
        return;
    };
    style_button(&button, COLOR_BUTTON, COLOR_TEXT, "Segoe UI, 13px");
    let mut view = View::from(&button);
    toolbar.add_child_view(Some(&mut view));
}

fn navigate_address(state: &Arc<Mutex<TabState>>, address: &str) {
    let Some(url) = address_to_url(address) else {
        return;
    };
    let url = CefString::from(url.as_str());
    let browser = state.lock().ok().and_then(|state| state.active_browser());
    if let Some(browser) = browser {
        if let Some(frame) = browser.main_frame() {
            super::diagnostics::record(
                "navigation.requested",
                &format!(
                    "browser_id={} origin={}",
                    browser.identifier(),
                    super::diagnostics::url_origin(&url.to_string())
                ),
            );
            frame.load_url(Some(&url));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BrowserShortcut {
    NewTab,
    CloseTab,
    Reload,
    FocusAddress,
    BookmarkPage,
    FindPage,
    FindNext,
    FindPrevious,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    Back,
    Forward,
    NextTab,
    PreviousTab,
}

fn browser_shortcut_for_key(key_code: i32, modifiers: u32) -> Option<BrowserShortcut> {
    const SHIFT_DOWN: u32 = 1 << 1;
    const CONTROL_DOWN: u32 = 1 << 2;
    const ALT_DOWN: u32 = 1 << 3;

    if modifiers & ALT_DOWN != 0 {
        if modifiers & (CONTROL_DOWN | SHIFT_DOWN) != 0 {
            return None;
        }
        return match key_code {
            37 => Some(BrowserShortcut::Back),
            39 => Some(BrowserShortcut::Forward),
            _ => None,
        };
    }
    if modifiers & CONTROL_DOWN == 0 {
        return None;
    }
    if matches!(key_code, 187 | 107) {
        return Some(BrowserShortcut::ZoomIn);
    }
    if matches!(key_code, 189 | 109) && modifiers & SHIFT_DOWN == 0 {
        return Some(BrowserShortcut::ZoomOut);
    }
    if matches!(key_code, 48 | 96) && modifiers & SHIFT_DOWN == 0 {
        return Some(BrowserShortcut::ResetZoom);
    }

    match key_code {
        76 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::FocusAddress),
        70 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::FindPage),
        71 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::FindNext),
        71 => Some(BrowserShortcut::FindPrevious),
        68 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::BookmarkPage),
        84 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::NewTab),
        87 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::CloseTab),
        82 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::Reload),
        9 if modifiers & SHIFT_DOWN == 0 => Some(BrowserShortcut::NextTab),
        9 => Some(BrowserShortcut::PreviousTab),
        _ => None,
    }
}

pub fn handle_keyboard_shortcut(state: &Arc<Mutex<TabState>>, event: &KeyEvent) -> bool {
    if event.type_.get_raw() != KeyEventType::RAWKEYDOWN.get_raw() {
        return false;
    }
    if event.windows_key_code == 27 {
        let find_visible = state
            .lock()
            .map(|state| state.find_visible)
            .unwrap_or(false);
        if find_visible {
            if let Ok(mut state) = state.lock() {
                state.close_find();
            }
            return true;
        }
    }
    let Some(shortcut) = browser_shortcut_for_key(event.windows_key_code, event.modifiers) else {
        return false;
    };

    match shortcut {
        BrowserShortcut::NewTab => open_new_tab(state),
        BrowserShortcut::CloseTab => {
            let key = state
                .lock()
                .ok()
                .and_then(|state| state.tabs.get(state.active_index).map(|tab| tab.key));
            if let Some(key) = key {
                close_tab(state, key);
            }
        }
        BrowserShortcut::Reload => {
            let browser = state.lock().ok().and_then(|state| state.active_browser());
            if let Some(browser) = browser {
                browser.reload();
            }
        }
        BrowserShortcut::FocusAddress => {
            if let Ok(state) = state.lock() {
                if let Some(address_bar) = state.address_bar.as_ref() {
                    address_bar.request_focus();
                    address_bar.select_all(0);
                }
            }
        }
        BrowserShortcut::BookmarkPage => toggle_active_bookmark(state),
        BrowserShortcut::FindPage => {
            if let Ok(mut state) = state.lock() {
                state.show_find();
            }
        }
        BrowserShortcut::FindNext | BrowserShortcut::FindPrevious => {
            if let Ok(state) = state.lock() {
                state.find_active(shortcut == BrowserShortcut::FindNext, true);
            }
        }
        BrowserShortcut::ZoomIn | BrowserShortcut::ZoomOut | BrowserShortcut::ResetZoom => {
            let browser = state.lock().ok().and_then(|state| state.active_browser());
            if let Some(browser) = browser {
                let action = match shortcut {
                    BrowserShortcut::ZoomIn => ZoomAction::In,
                    BrowserShortcut::ZoomOut => ZoomAction::Out,
                    _ => ZoomAction::Reset,
                };
                apply_zoom(&browser, action);
            }
        }
        BrowserShortcut::Back | BrowserShortcut::Forward => {
            let browser = state.lock().ok().and_then(|state| state.active_browser());
            if let Some(browser) = browser {
                if shortcut == BrowserShortcut::Back {
                    browser.go_back();
                } else {
                    browser.go_forward();
                }
            }
        }
        BrowserShortcut::NextTab | BrowserShortcut::PreviousTab => {
            if let Ok(mut state) = state.lock() {
                let tab_count = state.tabs.len();
                if tab_count > 1 {
                    let next_index = if shortcut == BrowserShortcut::PreviousTab {
                        (state.active_index + tab_count - 1) % tab_count
                    } else {
                        (state.active_index + 1) % tab_count
                    };
                    state.select_tab(next_index);
                }
            }
        }
    }
    true
}

fn address_to_url(address: &str) -> Option<String> {
    let address = address.trim();
    if address.is_empty() {
        return None;
    }
    let is_web_url = address
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
        || address
            .get(..8)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"));
    if is_web_url || address.starts_with("about:") {
        return Some(address.to_owned());
    }
    if address.contains("://") {
        return None;
    }

    let possible_host = address
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        .map(|(host, _)| host)
        .unwrap_or(address);
    let looks_like_host = possible_host.contains('.')
        || possible_host.eq_ignore_ascii_case("localhost");
    if looks_like_host
        && !address.contains('@')
        && !address.chars().any(char::is_whitespace)
    {
        return Some(format!("https://{address}"));
    }
    Some(format!(
        "https://yandex.ru/search/?text={}",
        encode_query_component(address)
    ))
}

fn encode_query_component(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn display_address(url: &str) -> &str {
    if super::start_page::is_start_page_url(url) || url == "about:blank" {
        ""
    } else {
        url
    }
}

fn close_tab(state: &Arc<Mutex<TabState>>, key: u64) {
    let browser = {
        let Ok(state) = state.lock() else {
            return;
        };
        let Some(tab) = state.tabs.iter().find(|tab| tab.key == key) else {
            return;
        };
        tab.view.browser()
    };
    let browser_id = browser
        .as_ref()
        .map(|browser| browser.identifier())
        .unwrap_or_default();
    super::diagnostics::record(
        "tab.close_requested",
        &format!("key={} browser_id={}", key, browser_id),
    );

    // Closing the last tab closes the final CEF browser and therefore the application window.
    // For other tabs, CEF's normal lifecycle callback removes the BrowserView and its controls.
    if let Some(host) = browser.and_then(|browser| browser.host()) {
        host.close_browser(0);
    }
}

fn append_tab(state: &Arc<Mutex<TabState>>, browser_view: BrowserView, url: &str) {
    let (index, key, tab_strip, tab_strip_layout, content_panel) = {
        let mut state = state.lock().expect("Tab state mutex poisoned");
        let key = state.next_tab_key;
        state.next_tab_key = state.next_tab_key.wrapping_add(1);
        (
            state.tabs.len(),
            key,
            state.tab_strip.clone(),
            state.tab_strip_layout.clone(),
            state.content_panel.clone(),
        )
    };

    let mut delegate = TabButtonDelegate::new(Arc::downgrade(state), key);
    let label = CefString::from(format!("Вкладка {}", index + 1).as_str());
    let Some(button) = label_button_create(Some(&mut delegate), Some(&label)) else {
        return;
    };
    style_button(&button, COLOR_TAB_IDLE, COLOR_TEXT, "Segoe UI, 13px");
    let mut close_delegate = CloseTabButtonDelegate::new(Arc::downgrade(state), key);
    let close_label = CefString::from("×");
    let Some(close_button) =
        label_button_create(Some(&mut close_delegate), Some(&close_label))
    else {
        return;
    };
    style_button(&close_button, COLOR_TAB_IDLE, COLOR_MUTED, "Segoe UI, 13px");
    browser_view.set_visible(0);
    let mut browser_child = View::from(&browser_view);
    content_panel.add_child_view(Some(&mut browser_child));

    let mut button_view = View::from(&button);
    tab_strip.add_child_view(Some(&mut button_view));
    tab_strip_layout.set_flex_for_view(Some(&mut button_view), 1);
    let mut close_button_view = View::from(&close_button);
    tab_strip.add_child_view(Some(&mut close_button_view));

    let browser = browser_view.browser();
    let id = browser.as_ref().map(|browser| browser.identifier());
    let is_loading = browser.as_ref().is_some_and(|browser| browser.is_loading() != 0);
    let can_go_back = browser.as_ref().is_some_and(|browser| browser.can_go_back() != 0);
    let can_go_forward = browser
        .as_ref()
        .is_some_and(|browser| browser.can_go_forward() != 0);
    let mut state = state.lock().expect("Tab state mutex poisoned");
    state.tabs.push(BrowserTab {
        key,
        view: browser_view,
        button,
        close_button,
        id,
        url: url.to_owned(),
        title: None,
        is_loading,
        can_go_back,
        can_go_forward,
    });
    super::diagnostics::record(
        "tab.created",
        &format!(
            "key={} browser_id={:?} origin={}",
            key,
            id,
            super::diagnostics::url_origin(url)
        ),
    );
    state.select_tab(index);
}

fn open_new_tab(state: &Arc<Mutex<TabState>>) {
    let (active_browser, runtime_style) = {
        let Ok(state) = state.lock() else {
            return;
        };
        (state.active_browser(), state.runtime_style)
    };
    let Some(browser) = active_browser else {
        return;
    };
    let Some(mut client) = browser.host().and_then(|host| host.client()) else {
        return;
    };
    let url = super::start_page::data_url();
    let settings = BrowserSettings::default();
    let mut delegate = ShellBrowserViewDelegate::new(runtime_style);
    if let Some(browser_view) = browser_view_create(
        Some(&mut client),
        Some(&url),
        Some(&settings),
        None,
        None,
        Some(&mut delegate),
    ) {
        append_tab(state, browser_view, "");
    }
}

fn create_bookmark_button(
    state: &Arc<Mutex<TabState>>,
    label: &str,
    url: &str,
) -> Option<LabelButton> {
    let mut delegate = BookmarkButtonDelegate::new(Arc::downgrade(state), url.to_owned());
    let label = CefString::from(label);
    let button = label_button_create(Some(&mut delegate), Some(&label))?;
    style_button(&button, COLOR_BUTTON, COLOR_TEXT, "Segoe UI, 13px");
    Some(button)
}

fn add_bookmark_button(
    toolbar: &mut Panel,
    state: &Arc<Mutex<TabState>>,
    label: &str,
    url: &str,
) {
    let Some(button) = create_bookmark_button(state, label, url) else {
        return;
    };
    let mut view = View::from(&button);
    toolbar.add_child_view(Some(&mut view));
}

fn add_saved_bookmark_buttons(state: &Arc<Mutex<TabState>>, bookmark: &super::bookmarks::Bookmark) {
    let (mut bookmarks_bar, mut sidebar_panel, show_in_bar) = {
        let Ok(state) = state.lock() else {
            return;
        };
        (
            state.bookmarks_bar.clone(),
            state.sidebar_panel.clone(),
            state.bookmark_buttons.len() < 4,
        )
    };
    let Some(sidebar_button) = create_bookmark_button(state, &bookmark.title, &bookmark.url) else {
        return;
    };
    let toolbar_button = if show_in_bar {
        create_bookmark_button(state, &bookmark.title, &bookmark.url)
    } else {
        None
    };

    let mut sidebar_view = View::from(&sidebar_button);
    sidebar_panel.add_child_view(Some(&mut sidebar_view));
    if let Some(button) = toolbar_button.as_ref() {
        let mut toolbar_view = View::from(button);
        bookmarks_bar.add_child_view(Some(&mut toolbar_view));
    }
    if let Ok(mut state) = state.lock() {
        state.bookmark_buttons.push(BookmarkButtons {
            url: bookmark.url.clone(),
            toolbar_button,
            sidebar_button,
        });
    }
}

fn toggle_active_bookmark(state: &Arc<Mutex<TabState>>) {
    let (bookmark, added, removed_buttons, bookmarks_snapshot) = {
        let Ok(mut state) = state.lock() else {
            return;
        };
        let Some(tab) = state.tabs.get(state.active_index) else {
            return;
        };
        let url = tab.url.clone();
        if !super::bookmarks::is_bookmarkable_url(&url) {
            super::diagnostics::record("bookmark.ignored", "reason=unsupported_url");
            return;
        }
        let title = tab
            .title
            .as_deref()
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| super::diagnostics::url_origin(&url));
        let title = title
            .chars()
            .map(|character| if character.is_control() { ' ' } else { character })
            .collect::<String>();
        let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
        let title = title.chars().take(256).collect::<String>();
        let bookmark = super::bookmarks::Bookmark { title, url };

        if let Some(index) = state
            .bookmarks
            .iter()
            .position(|item| item.url == bookmark.url)
        {
            state.bookmarks.remove(index);
            let removed_buttons = state
                .bookmark_buttons
                .iter()
                .position(|item| item.url == bookmark.url)
                .map(|index| state.bookmark_buttons.remove(index));
            state.refresh_bookmark_toggle();
            (bookmark, false, removed_buttons, state.bookmarks.clone())
        } else {
            if state.bookmarks.len() >= super::bookmarks::MAX_BOOKMARKS {
                super::diagnostics::record("bookmark.ignored", "reason=bookmark_limit");
                return;
            }
            state.bookmarks.push(bookmark.clone());
            state.refresh_bookmark_toggle();
            (bookmark, true, None, state.bookmarks.clone())
        }
    };

    if let Some(buttons) = removed_buttons {
        if let Ok(state) = state.lock() {
            let mut sidebar_button = View::from(&buttons.sidebar_button);
            state
                .sidebar_panel
                .remove_child_view(Some(&mut sidebar_button));
            if let Some(toolbar_button) = buttons.toolbar_button.as_ref() {
                let mut toolbar_button = View::from(toolbar_button);
                state
                    .bookmarks_bar
                    .remove_child_view(Some(&mut toolbar_button));
            }
        }
    } else if added {
        add_saved_bookmark_buttons(state, &bookmark);
    }

    super::diagnostics::record(
        if added {
            "bookmark.added"
        } else {
            "bookmark.removed"
        },
        &format!("origin={}", super::diagnostics::url_origin(&bookmark.url)),
    );
    if let Err(error) = super::bookmarks::save(&bookmarks_snapshot) {
        super::diagnostics::record(
            "bookmark.store_failed",
            &format!("kind={:?}", error.kind()),
        );
    }
}

fn add_navigation_button(
    toolbar: &mut Panel,
    state: &Arc<Mutex<TabState>>,
    label: &str,
    action: NavigationAction,
) {
    let mut delegate = NavigationButtonDelegate::new(Arc::downgrade(state), action);
    let label = CefString::from(label);
    let Some(button) = label_button_create(Some(&mut delegate), Some(&label)) else {
        return;
    };
    style_button(&button, COLOR_BUTTON, COLOR_TEXT, "Segoe UI, 17px");
    if let Ok(mut state) = state.lock() {
        match action {
            NavigationAction::Back => state.back_button = Some(button.clone()),
            NavigationAction::Forward => state.forward_button = Some(button.clone()),
            NavigationAction::Reload => state.reload_button = Some(button.clone()),
            _ => {}
        }
        state.refresh_navigation_buttons();
    }
    let mut view = View::from(&button);
    toolbar.add_child_view(Some(&mut view));
}

/// Build a tabbed Views window. CEF controls use weak controller references to avoid ownership cycles.
pub fn create_root_view(
    browser_view: BrowserView,
    initial_address: &str,
    runtime_style: RuntimeStyle,
) -> Option<(Panel, Arc<Mutex<TabState>>)> {
    let root = panel_create(None)?;
    root.set_background_color(COLOR_CHROME_BG);
    let root_settings = BoxLayoutSettings {
        horizontal: 0,
        ..Default::default()
    };
    let root_layout = root.set_to_box_layout(Some(&root_settings))?;

    let mut tab_strip_delegate = ChromeRowPanelDelegate::new(42);
    let mut tab_strip = panel_create(Some(&mut tab_strip_delegate))?;
    tab_strip.set_background_color(COLOR_CHROME_BG);
    let tab_strip_settings = BoxLayoutSettings {
        horizontal: 1,
        between_child_spacing: 4,
        ..Default::default()
    };
    let tab_strip_layout = tab_strip.set_to_box_layout(Some(&tab_strip_settings))?;

    let mut toolbar_delegate = ChromeRowPanelDelegate::new(52);
    let mut toolbar = panel_create(Some(&mut toolbar_delegate))?;
    toolbar.set_background_color(COLOR_TOOLBAR);
    let toolbar_settings = BoxLayoutSettings {
        horizontal: 1,
        between_child_spacing: 6,
        ..Default::default()
    };
    let toolbar_layout = toolbar.set_to_box_layout(Some(&toolbar_settings))?;

    let mut bookmarks_delegate = ChromeRowPanelDelegate::new(38);
    let mut bookmarks_bar = panel_create(Some(&mut bookmarks_delegate))?;
    bookmarks_bar.set_background_color(COLOR_BOOKMARKS);
    let bookmarks_settings = BoxLayoutSettings {
        horizontal: 1,
        between_child_spacing: 3,
        ..Default::default()
    };
    let _bookmarks_layout = bookmarks_bar.set_to_box_layout(Some(&bookmarks_settings))?;

    let mut find_bar_delegate = ChromeRowPanelDelegate::new(38);
    let mut find_bar = panel_create(Some(&mut find_bar_delegate))?;
    find_bar.set_background_color(COLOR_TOOLBAR);
    let find_bar_settings = BoxLayoutSettings {
        horizontal: 1,
        between_child_spacing: 4,
        ..Default::default()
    };
    let find_bar_layout = find_bar.set_to_box_layout(Some(&find_bar_settings))?;
    find_bar.set_visible(0);

    let mut sidebar_delegate = SidebarPanelDelegate::new();
    let mut sidebar_panel = panel_create(Some(&mut sidebar_delegate))?;
    sidebar_panel.set_background_color(COLOR_SIDEBAR);
    let sidebar_settings = BoxLayoutSettings {
        horizontal: 0,
        between_child_spacing: 5,
        ..Default::default()
    };
    sidebar_panel.set_to_box_layout(Some(&sidebar_settings))?;
    let sidebar_view_size = Size {
        width: 220,
        height: 600,
    };
    let mut sidebar_content_view = View::from(&sidebar_panel);
    let mut sidebar_scroll_view = scroll_view_create(None)?;
    sidebar_scroll_view.set_size(Some(&sidebar_view_size));
    sidebar_scroll_view.set_content_view(Some(&mut sidebar_content_view));
    sidebar_scroll_view.set_visible(0);

    let content_panel = panel_create(None)?;
    content_panel.set_background_color(COLOR_TOOLBAR);
    content_panel.set_to_fill_layout()?;

    let body_panel = panel_create(None)?;
    body_panel.set_background_color(COLOR_TOOLBAR);
    let body_settings = BoxLayoutSettings {
        horizontal: 1,
        between_child_spacing: 0,
        ..Default::default()
    };
    let body_layout = body_panel.set_to_box_layout(Some(&body_settings))?;
    let mut sidebar_view = View::from(&sidebar_scroll_view);
    body_panel.add_child_view(Some(&mut sidebar_view));
    let mut content_body_view = View::from(&content_panel);
    body_panel.add_child_view(Some(&mut content_body_view));
    body_layout.set_flex_for_view(Some(&mut content_body_view), 1);

    let bookmarks = super::bookmarks::load();
    let state = Arc::new(Mutex::new(TabState {
        tab_strip: tab_strip.clone(),
        tab_strip_layout,
        sidebar_panel: sidebar_panel.clone(),
        sidebar_scroll_view: sidebar_scroll_view.clone(),
        sidebar_visible: false,
        bookmarks_bar: bookmarks_bar.clone(),
        bookmark_buttons: Vec::new(),
        bookmark_toggle_button: None,
        back_button: None,
        forward_button: None,
        reload_button: None,
        find_panel: find_bar.clone(),
        find_visible: false,
        find_field: None,
        bookmarks,
        content_panel: content_panel.clone(),
        tabs: Vec::new(),
        next_tab_key: 1,
        active_index: 0,
        address_bar: None,
        runtime_style,
    }));

    let mut find_field_delegate = FindBarTextfieldDelegate::new(Arc::downgrade(&state));
    let find_field = textfield_create(Some(&mut find_field_delegate))?;
    find_field.set_background_color(COLOR_FIELD);
    let find_font = CefString::from("Segoe UI, 13px");
    find_field.set_font_list(Some(&find_font));
    let find_placeholder = CefString::from("Найти на странице");
    find_field.set_placeholder_text(Some(&find_placeholder));
    state
        .lock()
        .expect("Tab state mutex poisoned")
        .find_field = Some(find_field.clone());
    let mut find_field_view = View::from(&find_field);
    find_bar.add_child_view(Some(&mut find_field_view));
    find_bar_layout.set_flex_for_view(Some(&mut find_field_view), 1);
    add_find_button(&mut find_bar, &state, "‹", FindAction::Previous);
    add_find_button(&mut find_bar, &state, "›", FindAction::Next);
    add_find_button(&mut find_bar, &state, "×", FindAction::Close);

    add_bookmark_button(&mut sidebar_panel, &state, "Яндекс", "https://yandex.ru/");
    add_bookmark_button(
        &mut sidebar_panel,
        &state,
        "Почта",
        "https://mail.yandex.ru/",
    );
    add_bookmark_button(
        &mut sidebar_panel,
        &state,
        "Видео",
        "https://www.youtube.com/",
    );
    add_bookmark_button(
        &mut sidebar_panel,
        &state,
        "Карты",
        "https://yandex.ru/maps/",
    );
    add_bookmark_button(
        &mut sidebar_panel,
        &state,
        "ВКонтакте",
        "https://vk.com/",
    );
    add_bookmark_button(
        &mut sidebar_panel,
        &state,
        "GitHub",
        "https://github.com/",
    );

    let mut sidebar_button_delegate = SidebarButtonDelegate::new(Arc::downgrade(&state));
    let sidebar_button_label = CefString::from("Закладки");
    let sidebar_button = label_button_create(
        Some(&mut sidebar_button_delegate),
        Some(&sidebar_button_label),
    )?;
    style_button(&sidebar_button, COLOR_BUTTON, COLOR_TEXT, "Segoe UI, 13px");

    add_navigation_button(&mut toolbar, &state, "‹", NavigationAction::Back);
    add_navigation_button(&mut toolbar, &state, "›", NavigationAction::Forward);
    add_navigation_button(&mut toolbar, &state, "⟳", NavigationAction::Reload);
    add_navigation_button(&mut toolbar, &state, "⌂", NavigationAction::Home);
    add_navigation_button(&mut toolbar, &state, "−", NavigationAction::ZoomOut);
    add_navigation_button(&mut toolbar, &state, "100%", NavigationAction::ResetZoom);
    add_navigation_button(&mut toolbar, &state, "+", NavigationAction::ZoomIn);

    let mut sidebar_button_view = View::from(&sidebar_button);
    toolbar.add_child_view(Some(&mut sidebar_button_view));

    add_bookmark_button(
        &mut bookmarks_bar,
        &state,
        "Яндекс",
        "https://yandex.ru/",
    );
    add_bookmark_button(
        &mut bookmarks_bar,
        &state,
        "Почта",
        "https://mail.yandex.ru/",
    );
    add_bookmark_button(
        &mut bookmarks_bar,
        &state,
        "Видео",
        "https://www.youtube.com/",
    );
    add_bookmark_button(
        &mut bookmarks_bar,
        &state,
        "Карты",
        "https://yandex.ru/maps/",
    );
    add_bookmark_button(
        &mut bookmarks_bar,
        &state,
        "ВКонтакте",
        "https://vk.com/",
    );
    add_bookmark_button(
        &mut bookmarks_bar,
        &state,
        "GitHub",
        "https://github.com/",
    );

    let saved_bookmarks = state
        .lock()
        .expect("Tab state mutex poisoned")
        .bookmarks
        .clone();
    for bookmark in &saved_bookmarks {
        add_saved_bookmark_buttons(&state, bookmark);
    }

    let mut address_delegate = AddressBarDelegate::new(Arc::downgrade(&state));
    let address_bar = textfield_create(Some(&mut address_delegate))?;
    address_bar.set_background_color(COLOR_FIELD);
    let address_font = CefString::from("Segoe UI, 14px");
    address_bar.set_font_list(Some(&address_font));
    let placeholder = CefString::from("Поиск в Яндексе или адрес сайта");
    address_bar.set_placeholder_text(Some(&placeholder));
    let initial_address = CefString::from(initial_address);
    address_bar.set_text(Some(&initial_address));
    state
        .lock()
        .expect("Tab state mutex poisoned")
        .address_bar = Some(address_bar.clone());

    let mut address_view = View::from(&address_bar);
    toolbar.add_child_view(Some(&mut address_view));
    toolbar_layout.set_flex_for_view(Some(&mut address_view), 1);

    let mut bookmark_toggle_delegate =
        BookmarkToggleButtonDelegate::new(Arc::downgrade(&state));
    let bookmark_toggle_label = CefString::from("☆");
    let bookmark_toggle_button = label_button_create(
        Some(&mut bookmark_toggle_delegate),
        Some(&bookmark_toggle_label),
    )?;
    style_button(
        &bookmark_toggle_button,
        COLOR_BUTTON,
        COLOR_TEXT,
        "Segoe UI, 18px",
    );
    state
        .lock()
        .expect("Tab state mutex poisoned")
        .bookmark_toggle_button = Some(bookmark_toggle_button.clone());
    state
        .lock()
        .expect("Tab state mutex poisoned")
        .refresh_bookmark_toggle();
    let mut bookmark_toggle_view = View::from(&bookmark_toggle_button);
    toolbar.add_child_view(Some(&mut bookmark_toggle_view));

    let mut go_delegate = GoButtonDelegate::new(Arc::downgrade(&state));
    let go_label = CefString::from("Перейти");
    let go_button = label_button_create(Some(&mut go_delegate), Some(&go_label))?;
    style_button(&go_button, COLOR_ACCENT, COLOR_TEXT, "Segoe UI, Bold 13px");
    let mut go_view = View::from(&go_button);
    toolbar.add_child_view(Some(&mut go_view));

    let mut new_tab_delegate = NewTabButtonDelegate::new(Arc::downgrade(&state));
    let new_tab_label = CefString::from("+");
    let new_tab_button = label_button_create(Some(&mut new_tab_delegate), Some(&new_tab_label))?;
    style_button(&new_tab_button, COLOR_BUTTON, COLOR_TEXT, "Segoe UI, 18px");
    let mut new_tab_view = View::from(&new_tab_button);
    tab_strip.add_child_view(Some(&mut new_tab_view));

    let mut tab_strip_view = View::from(&tab_strip);
    root.add_child_view(Some(&mut tab_strip_view));
    let mut toolbar_view = View::from(&toolbar);
    root.add_child_view(Some(&mut toolbar_view));
    let mut bookmarks_view = View::from(&bookmarks_bar);
    root.add_child_view(Some(&mut bookmarks_view));
    let mut find_bar_view = View::from(&find_bar);
    root.add_child_view(Some(&mut find_bar_view));
    let mut body_view = View::from(&body_panel);
    root.add_child_view(Some(&mut body_view));
    root_layout.set_flex_for_view(Some(&mut body_view), 1);

    append_tab(&state, browser_view, initial_address.to_string().as_str());
    Some((root, state))
}

#[cfg(test)]
mod tests {
    use super::{
        BrowserShortcut, ZoomAction, address_to_url, browser_shortcut_for_key, display_tab_label,
        navigation_availability, next_zoom_level,
    };

    #[test]
    fn browser_shortcuts_require_control_and_respect_shift_variants() {
        const CONTROL: u32 = 1 << 2;
        const SHIFT: u32 = 1 << 1;
        const ALT: u32 = 1 << 3;

        assert_eq!(browser_shortcut_for_key(84, CONTROL), Some(BrowserShortcut::NewTab));
        assert_eq!(browser_shortcut_for_key(87, CONTROL), Some(BrowserShortcut::CloseTab));
        assert_eq!(browser_shortcut_for_key(82, CONTROL), Some(BrowserShortcut::Reload));
        assert_eq!(browser_shortcut_for_key(76, CONTROL), Some(BrowserShortcut::FocusAddress));
        assert_eq!(browser_shortcut_for_key(68, CONTROL), Some(BrowserShortcut::BookmarkPage));
        assert_eq!(browser_shortcut_for_key(70, CONTROL), Some(BrowserShortcut::FindPage));
        assert_eq!(browser_shortcut_for_key(71, CONTROL), Some(BrowserShortcut::FindNext));
        assert_eq!(
            browser_shortcut_for_key(71, CONTROL | SHIFT),
            Some(BrowserShortcut::FindPrevious)
        );
        assert_eq!(browser_shortcut_for_key(187, CONTROL | SHIFT), Some(BrowserShortcut::ZoomIn));
        assert_eq!(browser_shortcut_for_key(189, CONTROL), Some(BrowserShortcut::ZoomOut));
        assert_eq!(browser_shortcut_for_key(48, CONTROL), Some(BrowserShortcut::ResetZoom));
        assert_eq!(browser_shortcut_for_key(37, ALT), Some(BrowserShortcut::Back));
        assert_eq!(browser_shortcut_for_key(39, ALT), Some(BrowserShortcut::Forward));
        assert_eq!(browser_shortcut_for_key(37, ALT | CONTROL), None);
        assert_eq!(browser_shortcut_for_key(9, CONTROL), Some(BrowserShortcut::NextTab));
        assert_eq!(
            browser_shortcut_for_key(9, CONTROL | SHIFT),
            Some(BrowserShortcut::PreviousTab)
        );
        assert_eq!(browser_shortcut_for_key(84, 0), None);
        assert_eq!(browser_shortcut_for_key(84, CONTROL | ALT), None);
        assert_eq!(browser_shortcut_for_key(84, CONTROL | SHIFT), None);
        assert_eq!(browser_shortcut_for_key(9, 0), None);
    }

    #[test]
    fn loading_state_is_reflected_in_a_safe_short_tab_label() {
        assert_eq!(display_tab_label(Some("  Example site  "), true), "… Example site");
        assert_eq!(display_tab_label(Some("page\nname"), false), "page name");
        assert_eq!(display_tab_label(None, false), "Новая вкладка");
    }

    #[test]
    fn navigation_buttons_follow_cef_history_availability() {
        assert_eq!(navigation_availability(0, 0), (false, false));
        assert_eq!(navigation_availability(1, 0), (true, false));
        assert_eq!(navigation_availability(0, 1), (false, true));
        assert_eq!(navigation_availability(1, 1), (true, true));
    }

    #[test]
    fn zoom_steps_are_bounded_and_reset_to_default() {
        assert_eq!(next_zoom_level(0.0, ZoomAction::In), 1.0);
        assert_eq!(next_zoom_level(2.0, ZoomAction::Out), 1.0);
        assert_eq!(next_zoom_level(10.0, ZoomAction::In), 10.0);
        assert_eq!(next_zoom_level(-10.0, ZoomAction::Out), -10.0);
        assert_eq!(next_zoom_level(6.0, ZoomAction::Reset), 0.0);
    }

    #[test]
    fn hostnames_open_directly_and_other_text_uses_yandex_search() {
        assert_eq!(
            address_to_url("example.com"),
            Some("https://example.com".into())
        );
        assert_eq!(
            address_to_url("localhost:3000"),
            Some("https://localhost:3000".into())
        );
        assert_eq!(
            address_to_url("doxaiz browser"),
            Some("https://yandex.ru/search/?text=doxaiz%20browser".into())
        );
        assert_eq!(
            address_to_url("name@example.com"),
            Some("https://yandex.ru/search/?text=name%40example.com".into())
        );
        assert_eq!(
            address_to_url("новый браузер"),
            Some(
                "https://yandex.ru/search/?text=%D0%BD%D0%BE%D0%B2%D1%8B%D0%B9%20%D0%B1%D1%80%D0%B0%D1%83%D0%B7%D0%B5%D1%80"
                    .into()
            )
        );
    }

    #[test]
    fn explicit_internal_and_web_urls_are_preserved() {
        assert_eq!(address_to_url("https://example.com/a"), Some("https://example.com/a".into()));
        assert_eq!(address_to_url("about:blank"), Some("about:blank".into()));
        assert_eq!(address_to_url(""), None);
        assert_eq!(address_to_url("   "), None);
        assert_eq!(
            address_to_url("javascript:alert(1)"),
            Some("https://yandex.ru/search/?text=javascript%3Aalert%281%29".into())
        );
    }
}

pub fn create_browser_view(
    client: &mut Client,
    url: &CefString,
    settings: &BrowserSettings,
    runtime_style: RuntimeStyle,
) -> Option<BrowserView> {
    let mut delegate = ShellBrowserViewDelegate::new(runtime_style);
    browser_view_create(
        Some(client),
        Some(url),
        Some(settings),
        None,
        None,
        Some(&mut delegate),
    )
}
