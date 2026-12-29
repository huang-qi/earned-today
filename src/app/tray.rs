//! Keep the native handle and the one-based SDL callback tokens private.
use crate::{
    gfx,
    ui::menu::{MenuAction, TRAY},
};
use sdl3_sys::everything::*;
use std::{
    ffi::CString,
    sync::atomic::{AtomicUsize, Ordering},
};

pub(super) fn take_action() -> Option<MenuAction> {
    let token = COMMAND.swap(0, Ordering::Relaxed);
    TRAY.get(token.checked_sub(1)?).copied()
}

static COMMAND: AtomicUsize = AtomicUsize::new(0);
unsafe extern "C" fn on_tray(data: *mut std::ffi::c_void, _: *mut SDL_TrayEntry) {
    COMMAND.store(data as usize, Ordering::Relaxed);
}
pub(super) struct Tray(*mut SDL_Tray);
impl Tray {
    fn with_icon<T>(avatar: &[u8], apply: impl FnOnce(*mut SDL_Surface) -> T) -> T {
        let (w, h, mut data) = gfx::decode(avatar);
        unsafe {
            let icon = SDL_CreateSurfaceFrom(
                w,
                h,
                SDL_PIXELFORMAT_RGBA32,
                data.as_mut_ptr().cast(),
                w * 4,
            );
            let result = apply(icon);
            SDL_DestroySurface(icon);
            result
        }
    }
    pub(super) fn set_icon(&self, avatar: &[u8]) {
        if !self.0.is_null() {
            Self::with_icon(avatar, |icon| unsafe { SDL_SetTrayIcon(self.0, icon) });
        }
    }
    pub(super) fn install(avatar: &[u8]) -> Self {
        unsafe {
            let tray = Self::with_icon(avatar, |icon| SDL_CreateTray(icon, c"工位爆金币".as_ptr()));
            if !tray.is_null() {
                let menu = SDL_CreateTrayMenu(tray);
                for (i, action) in TRAY.iter().enumerate() {
                    let name = CString::new(action.label()).unwrap();
                    let entry =
                        SDL_InsertTrayEntryAt(menu, -1, name.as_ptr(), SDL_TRAYENTRY_BUTTON);
                    SDL_SetTrayEntryCallback(entry, Some(on_tray), (i + 1) as *mut _);
                }
            }
            Self(tray)
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { SDL_DestroyTray(self.0) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn callbacks_deliver_one_action_and_keep_recover_separate_from_quit() {
        use MenuAction::*;
        for (index, action) in [
            Settings,
            Preview,
            Album,
            ToggleMini,
            TogglePrivacy,
            TogglePin,
            Recover,
            Quit,
        ]
        .into_iter()
        .enumerate()
        {
            // The callback reads only the one-based token.
            unsafe { on_tray((index + 1) as *mut _, std::ptr::null_mut()) };
            assert_eq!(take_action(), Some(action));
            assert_eq!(take_action(), None);
        }
    }
}
