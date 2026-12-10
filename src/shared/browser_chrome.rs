//! Minimal native CEF Views controls for the first Doxaiz shell iteration.

use cef::*;
use std::sync::{Arc, Mutex};

pub type AddressBarState = Arc<Mutex<Option<Textfield>>>;

#[derive(Clone, Copy)]
enum NavigationAction {
    Back,
    Forward,
    Reload,
}

fn main_browser() -> Option<Browser> {
    let handler = super::simple_handler::SimpleHandler::instance()?;
    let browser = handler
        .lock()
        .ok()?
        .main_browser();
    browser
}

wrap_button_delegate! {
    struct NavigationButtonDelegate {
        action: NavigationAction,
    }

    impl ViewDelegate {}

    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            let Some(browser) = main_browser() else {
                return;
            };

            match self.action {
                NavigationAction::Back => browser.go_back(),
                NavigationAction::Forward => browser.go_forward(),
                NavigationAction::Reload => browser.reload(),
            }
        }
    }
}

wrap_textfield_delegate! {
    struct AddressBarDelegate {
        _marker: (),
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
            let Some(url) = address_to_url(&address) else {
                return 1;
            };
            let url = CefString::from(url.as_str());
            if let Some(browser) = main_browser() {
                if let Some(frame) = browser.main_frame() {
                    frame.load_url(Some(&url));
                }
            }
            1
        }
    }
}

fn address_to_url(address: &str) -> Option<String> {
    let address = address.trim();
    if address.is_empty() || address.chars().any(char::is_whitespace) {
        return None;
    }
    if address.starts_with("http://")
        || address.starts_with("https://")
        || address.starts_with("about:")
    {
        return Some(address.to_owned());
    }
    if address.contains("://") {
        return None;
    }
    Some(format!("https://{address}"))
}

fn add_navigation_button(toolbar: &mut Panel, label: &str, action: NavigationAction) {
    let mut delegate = NavigationButtonDelegate::new(action);
    let label = CefString::from(label);
    let Some(button) = label_button_create(Some(&mut delegate), Some(&label)) else {
        return;
    };
    let mut view = View::from(&button);
    toolbar.add_child_view(Some(&mut view));
}

/// Build a vertical root view containing the Russian address/navigation bar and CEF page.
pub fn create_root_view(
    browser_view: &BrowserView,
    initial_address: &str,
    address_bar_state: AddressBarState,
) -> Option<Panel> {
    let mut root = panel_create(None)?;
    let root_settings = BoxLayoutSettings {
        horizontal: 0,
        ..Default::default()
    };
    let root_layout = root.set_to_box_layout(Some(&root_settings))?;

    let mut toolbar = panel_create(None)?;
    let toolbar_settings = BoxLayoutSettings {
        horizontal: 1,
        between_child_spacing: 6,
        ..Default::default()
    };
    let toolbar_layout = toolbar.set_to_box_layout(Some(&toolbar_settings))?;

    add_navigation_button(&mut toolbar, "Назад", NavigationAction::Back);
    add_navigation_button(&mut toolbar, "Вперёд", NavigationAction::Forward);
    add_navigation_button(&mut toolbar, "Обновить", NavigationAction::Reload);

    let mut address_delegate = AddressBarDelegate::new(());
    let mut address_bar = textfield_create(Some(&mut address_delegate))?;
    let placeholder = CefString::from("Адрес сайта (поиск пока не настроен)");
    address_bar.set_placeholder_text(Some(&placeholder));
    let initial_address = CefString::from(initial_address);
    address_bar.set_text(Some(&initial_address));
    *address_bar_state
        .lock()
        .expect("Address bar state mutex poisoned") = Some(address_bar.clone());

    let mut address_view = View::from(&address_bar);
    toolbar.add_child_view(Some(&mut address_view));
    toolbar_layout.set_flex_for_view(Some(&mut address_view), 1);

    let mut toolbar_view = View::from(&toolbar);
    root.add_child_view(Some(&mut toolbar_view));
    let mut browser_child = View::from(browser_view);
    root.add_child_view(Some(&mut browser_child));
    root_layout.set_flex_for_view(Some(&mut browser_child), 1);

    Some(root)
}
