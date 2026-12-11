use cef::*;
use super::browser_chrome::TabState;
use std::sync::{Arc, Mutex, OnceLock, Weak};

fn get_data_uri(data: &[u8], mime_type: &str) -> String {
    let data = CefString::from(&base64_encode(Some(data)));
    let uri = CefString::from(&uriencode(Some(&data), 0)).to_string();
    format!("data:{mime_type};base64,{uri}")
}

fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len().min(1024));
    for character in value.chars().take(1024) {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            character if character.is_control() => escaped.push(' '),
            character => escaped.push(character),
        }
    }
    escaped
}

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac::*;

#[cfg(target_os = "windows")]
mod win;
#[cfg(target_os = "windows")]
use win::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::*;

#[cfg(not(target_os = "macos"))]
fn platform_show_window(_browser: Option<&mut Browser>) {
    todo!("Implement platform_show_window for non-macOS platforms");
}

static SIMPLE_HANDLER_INSTANCE: OnceLock<Weak<Mutex<SimpleHandler>>> = OnceLock::new();

pub struct SimpleHandler {
    is_alloy_style: bool,
    browser_list: Vec<Browser>,
    is_closing: bool,
    weak_self: Weak<Mutex<Self>>,
    tab_state: Option<Weak<Mutex<TabState>>>,
}

impl SimpleHandler {
    pub fn instance() -> Option<Arc<Mutex<Self>>> {
        SIMPLE_HANDLER_INSTANCE
            .get()
            .and_then(|weak| weak.upgrade())
    }

    pub fn new(is_alloy_style: bool) -> Arc<Mutex<Self>> {
        Arc::new_cyclic(|weak| {
            if let Err(instance) = SIMPLE_HANDLER_INSTANCE.set(weak.clone()) {
                assert_eq!(instance.strong_count(), 0, "Replacing a viable instance");
            }

            Mutex::new(Self {
                is_alloy_style,
                browser_list: Vec::new(),
                is_closing: false,
                weak_self: weak.clone(),
                tab_state: None,
            })
        })
    }

    pub fn set_tab_state(&mut self, tab_state: Weak<Mutex<TabState>>) {
        self.tab_state = Some(tab_state);
    }

    fn on_keyboard_shortcut(&self, event: &KeyEvent) -> bool {
        self.tab_state
            .as_ref()
            .and_then(Weak::upgrade)
            .is_some_and(|state| super::browser_chrome::handle_keyboard_shortcut(&state, event))
    }

    fn on_address_change(
        &mut self,
        browser: Option<&mut Browser>,
        frame: Option<&mut Frame>,
        url: Option<&CefString>,
    ) {
        if frame.is_none_or(|frame| frame.is_main() == 0) {
            return;
        }
        let Some(browser) = browser else {
            return;
        };
        if browser.is_popup() != 0 {
            return;
        }
        let Some(url) = url else {
            return;
        };
        let Some(tab_state) = self.tab_state.as_ref().and_then(Weak::upgrade) else {
            return;
        };
        if let Ok(mut tab_state) = tab_state.lock() {
            tab_state.update_address(browser.identifier(), &url.to_string());
        }
    }

    fn on_loading_state_change(
        &mut self,
        browser: Option<&mut Browser>,
        is_loading: bool,
        can_go_back: i32,
        can_go_forward: i32,
    ) {
        let Some(browser) = browser else {
            return;
        };
        let Some(tab_state) = self.tab_state.as_ref().and_then(Weak::upgrade) else {
            return;
        };
        if let Ok(mut tab_state) = tab_state.lock() {
            tab_state.update_loading(browser.identifier(), is_loading, can_go_back, can_go_forward);
        }
    }

    fn on_title_change(&mut self, browser: Option<&mut Browser>, title: Option<&CefString>) {
        debug_assert_ne!(currently_on(ThreadId::UI), 0);

        let mut browser = browser.cloned();
        let Some(browser_ref) = browser.as_ref() else {
            return;
        };
        let title_text = title.map(CefString::to_string).unwrap_or_default();
        let active_tab = self
            .tab_state
            .as_ref()
            .and_then(Weak::upgrade)
            .and_then(|tab_state| {
                tab_state
                    .lock()
                    .ok()
                    .map(|mut tab_state| tab_state.update_title(browser_ref.identifier(), &title_text))
            });

        if active_tab.unwrap_or(true) {
            if let Some(browser_view) = browser_view_get_for_browser(browser.as_mut()) {
                if let Some(window) = browser_view.window() {
                    window.set_title(title);
                }
            } else if self.is_alloy_style {
                platform_title_change(browser.as_mut(), title);
            }
        }
    }

    fn on_after_created(&mut self, browser: Option<&mut Browser>) {
        debug_assert_ne!(currently_on(ThreadId::UI), 0);

        let browser = browser.cloned().expect("Browser is None");

        // Sanity-check the configured runtime style.
        assert_eq!(
            browser.host().expect("BrowserHost is None").runtime_style(),
            if self.is_alloy_style {
                RuntimeStyle::ALLOY
            } else {
                RuntimeStyle::CHROME
            }
        );
        super::diagnostics::record(
            "browser.created",
            &format!(
                "browser_id={} runtime_style={}",
                browser.identifier(),
                if self.is_alloy_style { "alloy" } else { "chrome" }
            ),
        );

        // Register the CEF browser with its corresponding Views tab and lifecycle list.
        if let Some(tab_state) = self.tab_state.as_ref().and_then(Weak::upgrade) {
            if let Ok(mut tab_state) = tab_state.lock() {
                tab_state.register_browser(&browser);
            }
        }
        self.browser_list.push(browser);
    }

    fn do_close(&mut self, _browser: Option<&mut Browser>) -> bool {
        debug_assert_ne!(currently_on(ThreadId::UI), 0);

        // Closing the main window requires special handling. See the DoClose()
        // documentation in the CEF header for a detailed destription of this
        // process.
        if self.browser_list.len() == 1 {
            // Set a flag to indicate that the window close should be allowed.
            self.is_closing = true;
        }

        // Allow the close. For windowed browsers this will result in the OS close
        // event being sent.
        false
    }

    fn on_before_close(&mut self, browser: Option<&mut Browser>) {
        debug_assert_ne!(currently_on(ThreadId::UI), 0);

        // Remove from the list of existing browsers.
        let mut browser = browser.cloned().expect("Browser is None");
        super::diagnostics::record(
            "browser.closing",
            &format!("browser_id={}", browser.identifier()),
        );
        if let Some(tab_state) = self.tab_state.as_ref().and_then(Weak::upgrade) {
            if let Ok(mut tab_state) = tab_state.lock() {
                tab_state.remove_browser(browser.identifier());
            }
        }
        if let Some(index) = self
            .browser_list
            .iter()
            .position(move |elem| elem.is_same(Some(&mut browser)) != 0)
        {
            self.browser_list.remove(index);
        }

        if self.browser_list.is_empty() {
            // All browser windows have closed. Quit the application message loop.
            quit_message_loop();
        }
    }

    fn on_load_error(
        &mut self,
        browser: Option<&mut Browser>,
        frame: Option<&mut Frame>,
        error_code: Errorcode,
        error_text: Option<&CefString>,
        failed_url: Option<&CefString>,
    ) {
        debug_assert_ne!(currently_on(ThreadId::UI), 0);

        let browser_id = browser
            .as_ref()
            .map(|browser| browser.identifier())
            .unwrap_or_default();
        let failed_url_text = failed_url.map(CefString::to_string).unwrap_or_default();
        let raw_error_code = sys::cef_errorcode_t::from(error_code) as i32;
        super::diagnostics::record(
            "navigation.failed",
            &format!(
                "browser_id={} error_code={} origin={}",
                browser_id,
                raw_error_code,
                super::diagnostics::url_origin(&failed_url_text)
            ),
        );

        // Allow Chrome to show the error page.
        if !self.is_alloy_style {
            return;
        }

        // Don't display an error for downloaded files.
        let error_code = sys::cef_errorcode_t::from(error_code);
        if error_code == sys::cef_errorcode_t::ERR_ABORTED {
            return;
        }
        let error_code = error_code as i32;

        let frame = frame.expect("Frame is None");

        // Display a load error message using a data: URI.
        let error_text = error_text
            .map(CefString::to_string)
            .map(|text| escape_html(&text))
            .unwrap_or_default();
        let failed_origin = failed_url
            .map(CefString::to_string)
            .map(|url| super::diagnostics::url_origin(&url))
            .map(|origin| escape_html(&origin))
            .unwrap_or_else(|| "unknown:".to_owned());
        let data = format!(
            r#"
            <html>
                <body bgcolor="white">
                    <h2>Failed to load {failed_origin} with error {error_text} ({error_code}).</h2>
                </body>
            </html>
            "#
        );

        let uri = get_data_uri(data.as_bytes(), "text/html");
        let uri = CefString::from(uri.as_str());
        frame.load_url(Some(&uri));
    }

    pub fn show_main_window(&mut self) {
        let thread_id = ThreadId::UI;
        if currently_on(thread_id) == 0 {
            // Execute on the UI thread.
            let this = self
                .weak_self
                .upgrade()
                .expect("Weak reference to SimpleHandler is None");
            let mut task = ShowMainWindow::new(this);
            post_task(thread_id, Some(&mut task));
            return;
        }

        let Some(mut main_browser) = self.browser_list.first().cloned() else {
            return;
        };

        if let Some(browser_view) = browser_view_get_for_browser(Some(&mut main_browser)) {
            // Show the window using the Views framework.
            if let Some(window) = browser_view.window() {
                window.show();
            }
        } else if self.is_alloy_style {
            platform_show_window(Some(&mut main_browser));
        }
    }

    pub fn close_all_browsers(&mut self, force_close: bool) {
        let thread_id = ThreadId::UI;
        if currently_on(thread_id) == 0 {
            // Execute on the UI thread.
            let this = self
                .weak_self
                .upgrade()
                .expect("Weak reference to SimpleHandler is None");
            let mut task = CloseAllBrowsers::new(this, force_close);
            post_task(thread_id, Some(&mut task));
            return;
        }

        for browser in self.browser_list.iter() {
            let browser_host = browser.host().expect("BrowserHost is None");
            browser_host.close_browser(force_close.into());
        }
    }

    pub fn is_closing(&self) -> bool {
        self.is_closing
    }

    pub fn main_browser(&self) -> Option<Browser> {
        self.browser_list.first().cloned()
    }
}

wrap_client! {
    pub struct SimpleHandlerClient {
        inner: Arc<Mutex<SimpleHandler>>,
    }

    impl Client {
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(SimpleHandlerKeyboardHandler::new(self.inner.clone()))
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(SimpleHandlerDisplayHandler::new(self.inner.clone()))
        }

        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(SimpleHandlerLifeSpanHandler::new(self.inner.clone()))
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(SimpleHandlerLoadHandler::new(self.inner.clone()))
        }
    }
}

wrap_keyboard_handler! {
    struct SimpleHandlerKeyboardHandler {
        inner: Arc<Mutex<SimpleHandler>>,
    }

    impl KeyboardHandler {
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::MSG>,
            _is_keyboard_shortcut: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            let Some(event) = event else {
                return 0;
            };
            let inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_keyboard_shortcut(event).into()
        }
    }
}

wrap_display_handler! {
    struct SimpleHandlerDisplayHandler {
        inner: Arc<Mutex<SimpleHandler>>,
    }

    impl DisplayHandler {
        fn on_address_change(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_address_change(browser, frame, url);
        }

        fn on_title_change(&self, browser: Option<&mut Browser>, title: Option<&CefString>) {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_title_change(browser, title);
        }
    }
}

wrap_life_span_handler! {
    struct SimpleHandlerLifeSpanHandler {
        inner: Arc<Mutex<SimpleHandler>>,
    }

    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_after_created(browser);
        }

        fn do_close(&self, browser: Option<&mut Browser>) -> i32 {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.do_close(browser).into()
        }

        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_before_close(browser);
        }
    }
}

wrap_load_handler! {
    struct SimpleHandlerLoadHandler {
        inner: Arc<Mutex<SimpleHandler>>,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            browser: Option<&mut Browser>,
            is_loading: i32,
            can_go_back: i32,
            can_go_forward: i32,
        ) {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_loading_state_change(browser, is_loading != 0, can_go_back, can_go_forward);
        }

        fn on_load_error(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            error_code: Errorcode,
            error_text: Option<&CefString>,
            failed_url: Option<&CefString>,
        ) {
            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.on_load_error(browser, frame, error_code, error_text, failed_url);
        }
    }
}

wrap_task! {
    struct ShowMainWindow {
        inner: Arc<Mutex<SimpleHandler>>,
    }

    impl Task {
        fn execute(&self) {
            debug_assert_ne!(currently_on(ThreadId::UI), 0);

            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.show_main_window();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::escape_html;

    #[test]
    fn escapes_untrusted_error_text_for_the_generated_error_page() {
        assert_eq!(
            escape_html("<script title=\"x\">a & b 'c'</script>"),
            "&lt;script title=&quot;x&quot;&gt;a &amp; b &#39;c&#39;&lt;/script&gt;"
        );
    }

    #[test]
    fn bounds_error_text_and_removes_control_characters() {
        assert_eq!(escape_html("a\nb"), "a b");
        assert_eq!(escape_html(&"x".repeat(1025)).len(), 1024);
    }
}

wrap_task! {
    struct CloseAllBrowsers {
        inner: Arc<Mutex<SimpleHandler>>,
        force_close: bool,
    }

    impl Task {
        fn execute(&self) {
            debug_assert_ne!(currently_on(ThreadId::UI), 0);

            let mut inner = self.inner.lock().expect("Failed to lock inner");
            inner.close_all_browsers(self.force_close);
        }
    }
}
