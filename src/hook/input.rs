use std::sync::atomic::{AtomicBool, Ordering};

use hudhook::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use hudhook::windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;
use hudhook::{BeforeWndProc, MessageFilter};

use crate::core::constants::{KEY_EJECT, KEY_MENU};

#[derive(Default)]
pub struct InputHandler {
    toggle_menu: AtomicBool,
}

impl InputHandler {
    pub fn on_wnd_proc(
        &self,
        _hwnd: HWND,
        umsg: u32,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> BeforeWndProc {
        if umsg != WM_KEYDOWN {
            return BeforeWndProc::Continue;
        }

        let key = wparam.0 as u16;
        if key == KEY_MENU {
            self.toggle_menu.store(true, Ordering::SeqCst);
            return BeforeWndProc::Break;
        }
        if key == KEY_EJECT {
            crate::hook::eject_cleanly();
            return BeforeWndProc::Break;
        }

        BeforeWndProc::Continue
    }

    pub fn take_menu_toggle(&self) -> bool {
        self.toggle_menu.swap(false, Ordering::SeqCst)
    }

    pub fn message_filter(menu_open: bool) -> MessageFilter {
        if menu_open {
            MessageFilter::InputAll
        } else {
            MessageFilter::empty()
        }
    }
}
