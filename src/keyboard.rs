use crossbeam_channel::Sender;
use std::thread;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, UnregisterHotKey, MOD_CONTROL, VK_CONTROL, VK_NEXT, VK_PRIOR,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_HOTKEY,
    WM_KEYDOWN, WM_SYSKEYDOWN,
};

pub const BRIGHTNESS_DOWN: i16 = -5;
pub const BRIGHTNESS_UP: i16 = 5;

#[derive(Clone, Copy)]
pub enum KeyboardAction {
    Brightness(i16),
    Contrast(i16),
}

pub fn primary_display_name() -> Option<String> {
    unsafe {
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFOEXW, MONITOR_DEFAULTTOPRIMARY,
        };
        use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;
        let monitor = MonitorFromWindow(GetDesktopWindow(), MONITOR_DEFAULTTOPRIMARY);
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFOEXW {
            monitorInfo: windows::Win32::Graphics::Gdi::MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFOEXW>() as u32,
                ..Default::default()
            },
            ..Default::default()
        };
        if GetMonitorInfoW(
            monitor,
            &mut info as *mut MONITORINFOEXW as *mut windows::Win32::Graphics::Gdi::MONITORINFO,
        )
        .as_bool()
        {
            let end = info
                .szDevice
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(info.szDevice.len());
            return Some(String::from_utf16_lossy(&info.szDevice[..end]));
        }
        None
    }
}

pub fn spawn(events: Sender<KeyboardAction>) {
    thread::Builder::new()
        .name("brightness-keyboard-hook".into())
        .spawn(move || unsafe {
            HOOK_SENDER = Some(events);
            let _ = RegisterHotKey(None, 0xB001, MOD_CONTROL, VK_PRIOR.0 as u32);
            let _ = RegisterHotKey(None, 0xB002, MOD_CONTROL, VK_NEXT.0 as u32);
            let _ = RegisterHotKey(
                None,
                0xB003,
                windows::Win32::UI::Input::KeyboardAndMouse::MOD_ALT,
                VK_PRIOR.0 as u32,
            );
            let _ = RegisterHotKey(
                None,
                0xB004,
                windows::Win32::UI::Input::KeyboardAndMouse::MOD_ALT,
                VK_NEXT.0 as u32,
            );
            let hook = SetWindowsHookExW(
                WH_KEYBOARD_LL,
                Some(callback),
                Some(HINSTANCE::default()),
                0,
            );
            if let Ok(hook) = hook {
                let mut message = MSG::default();
                while GetMessageW(&mut message, None, 0, 0).as_bool() {
                    if message.message == WM_HOTKEY {
                        if let Some(sender) = &HOOK_SENDER {
                            let action = match message.wParam.0 as u32 {
                                0xB001 => Some(KeyboardAction::Brightness(BRIGHTNESS_UP)),
                                0xB002 => Some(KeyboardAction::Brightness(BRIGHTNESS_DOWN)),
                                0xB003 => Some(KeyboardAction::Contrast(BRIGHTNESS_UP)),
                                0xB004 => Some(KeyboardAction::Contrast(BRIGHTNESS_DOWN)),
                                _ => None,
                            };
                            if let Some(action) = action {
                                let _ = sender.send(action);
                            }
                        }
                    }
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                let _ = UnhookWindowsHookEx(hook);
            }
            let _ = UnregisterHotKey(None, 0xB001);
            let _ = UnregisterHotKey(None, 0xB002);
            let _ = UnregisterHotKey(None, 0xB003);
            let _ = UnregisterHotKey(None, 0xB004);
            HOOK_SENDER = None;
        })
        .expect("failed to start keyboard hook");
}

static mut HOOK_SENDER: Option<Sender<KeyboardAction>> = None;

unsafe extern "system" fn callback(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && (wparam.0 == WM_KEYDOWN as usize || wparam.0 == WM_SYSKEYDOWN as usize)
    {
        let key = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let ctrl_down = GetAsyncKeyState(VK_CONTROL.0 as i32) < 0;
        let delta = match key.vkCode {
            0x8D => Some(BRIGHTNESS_DOWN), // VK_BRIGHTNESS_DOWN
            0x8E => Some(BRIGHTNESS_UP),   // VK_BRIGHTNESS_UP
            0x21 if ctrl_down => Some(BRIGHTNESS_UP),
            0x22 if ctrl_down => Some(BRIGHTNESS_DOWN),
            _ => None,
        };
        if let Some(delta) = delta {
            if let Some(sender) = &HOOK_SENDER {
                let _ = sender.send(KeyboardAction::Brightness(delta));
            }
        }
    }
    CallNextHookEx(Some(HHOOK::default()), code, wparam, lparam)
}
