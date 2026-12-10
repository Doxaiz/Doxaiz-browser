use cef::*;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use super::{
    browser_chrome::{create_browser_view, create_root_view, TabState},
    simple_handler::*,
};

wrap_window_delegate! {
    struct SimpleWindowDelegate {
        root_view: RefCell<Option<Panel>>,
        tab_state: RefCell<Option<Arc<Mutex<TabState>>>>,
        runtime_style: RuntimeStyle,
        initial_show_state: ShowState,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 1000,
                height: 700,
            }
        }
    }

    impl PanelDelegate {}

    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let root_view = self.root_view.borrow();
            let (Some(window), Some(root_view)) = (window, root_view.as_ref()) else {
                return;
            };
            window.set_to_fill_layout();
            let mut view = View::from(root_view);
            window.add_child_view(Some(&mut view));

            if self.initial_show_state != ShowState::HIDDEN {
                window.show();
            }
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            *self.tab_state.borrow_mut() = None;
            *self.root_view.borrow_mut() = None;
        }

        fn can_close(&self, _window: Option<&mut Window>) -> i32 {
            self.tab_state
                .borrow()
                .as_ref()
                .map(|state| {
                    let browsers = state
                        .lock()
                        .expect("Tab state mutex poisoned")
                        .browsers();
                    let mut can_close = 1;
                    for browser in browsers {
                        if browser
                            .host()
                            .is_some_and(|host| host.try_close_browser() == 0)
                        {
                            can_close = 0;
                        }
                    }
                    can_close
                })
                .unwrap_or(1)
        }

        fn initial_show_state(&self, _window: Option<&mut Window>) -> ShowState {
            self.initial_show_state
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            self.runtime_style
        }
    }
}

wrap_app! {
    pub struct SimpleApp;

    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(SimpleBrowserProcessHandler::new(RefCell::new(None)))
        }
    }
}

wrap_browser_process_handler! {
    struct SimpleBrowserProcessHandler {
        client: RefCell<Option<Client>>,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            debug_assert_ne!(currently_on(ThreadId::UI), 0);

            let command_line = command_line_get_global().expect("Failed to get command line");
            let use_alloy_style =
                command_line.has_switch(Some(&CefString::from("use-alloy-style"))) != 0;
            let runtime_style = if use_alloy_style {
                RuntimeStyle::ALLOY
            } else {
                RuntimeStyle::DEFAULT
            };
            super::diagnostics::record(
                "cef.initialized",
                if use_alloy_style {
                    "runtime_style=alloy"
                } else {
                    "runtime_style=chrome"
                },
            );

            {
                let mut client = self.client.borrow_mut();
                *client = Some(SimpleHandlerClient::new(SimpleHandler::new(use_alloy_style)));
            }

            let settings = BrowserSettings::default();
            let requested_url = CefString::from(
                &command_line.switch_value(Some(&CefString::from("url"))),
            )
            .to_string();
            let is_start_page = requested_url.is_empty();
            let url = if is_start_page {
                super::start_page::data_url()
            } else {
                CefString::from(requested_url.as_str())
            };
            let initial_address = if is_start_page {
                ""
            } else {
                requested_url.as_str()
            };

            // Use the tabbed Views shell by default. `--use-native` remains a raw-window probe.
            let use_views = command_line.has_switch(Some(&CefString::from("use-native"))) == 0;
            if use_views {
                let Some(mut client) = self.default_client() else {
                    return;
                };
                let Some(browser_view) =
                    create_browser_view(&mut client, &url, &settings, runtime_style)
                else {
                    return;
                };

                let (root_view, tab_state) =
                    create_root_view(browser_view, initial_address, runtime_style)
                        .expect("Failed to create the Doxaiz tabbed Views shell");

                if let Some(handler) = SimpleHandler::instance() {
                    handler
                        .lock()
                        .expect("SimpleHandler mutex poisoned")
                        .set_tab_state(Arc::downgrade(&tab_state));
                }

                let initial_show_state = CefString::from(
                    &command_line.switch_value(Some(&CefString::from("initial-show-state"))),
                )
                .to_string();
                let initial_show_state = match initial_show_state.as_str() {
                    "minimized" => ShowState::MINIMIZED,
                    "maximized" => ShowState::MAXIMIZED,
                    #[cfg(target_os = "macos")]
                    "hidden" => ShowState::HIDDEN,
                    _ => ShowState::NORMAL,
                };
                let mut delegate = SimpleWindowDelegate::new(
                    RefCell::new(Some(root_view)),
                    RefCell::new(Some(tab_state)),
                    runtime_style,
                    initial_show_state,
                );
                window_create_top_level(Some(&mut delegate));
            } else {
                let window_info = WindowInfo {
                    runtime_style,
                    ..Default::default()
                };
                #[cfg(target_os = "windows")]
                let window_info = window_info.set_as_popup(Default::default(), "Doxaiz CEF probe");

                let mut client = self.default_client();
                browser_host_create_browser(
                    Some(&window_info),
                    client.as_mut(),
                    Some(&url),
                    Some(&settings),
                    None,
                    None,
                );
            }
        }

        fn default_client(&self) -> Option<Client> {
            self.client.borrow().clone()
        }
    }
}
