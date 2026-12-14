//! The menu on screen: a window of its own over the title's, layered (per-pixel alpha), click-through, never
//! activated and never in the taskbar, at the top right of the title's picture (VIctory's F3 panel sits at the
//! top left, its F1 box in the middle). Hidden while the menu is closed, so a closed menu costs the title
//! nothing; VIctory's presenter and frame generation are not touched.

use leonida_menu::paint::Layers;

/// The picture the window shows: the menu's unselected layer with the selected one on the highlight's band,
/// as premultiplied BGRA rows (what `UpdateLayeredWindow` takes).
pub fn compose(layers: &Layers) -> Vec<u8> {
    let (w, h) = (layers.width as usize, layers.height as usize);
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let t = layers.weight(y);
        let base = (y * 2 * w) * 4;
        for x in 0..w {
            let a = &layers.pixels[base + x * 4..base + x * 4 + 4];
            let b = &layers.pixels[base + w * 4 + x * 4..base + w * 4 + x * 4 + 4];
            let p = if t <= 0.0 {
                [a[0], a[1], a[2], a[3]]
            } else if t >= 1.0 {
                [b[0], b[1], b[2], b[3]]
            } else {
                let u = 1.0 - t;
                [
                    (a[0] as f32 * u + b[0] as f32 * t).round() as u8,
                    (a[1] as f32 * u + b[1] as f32 * t).round() as u8,
                    (a[2] as f32 * u + b[2] as f32 * t).round() as u8,
                    (a[3] as f32 * u + b[3] as f32 * t).round() as u8,
                ]
            };
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    out
}

/// Where the window goes for a menu `width` wide over a picture whose top left is at (`x`, `y`) on the screen
/// and `client_width` wide: inset by `margin`, on the right (default) or the left, never outside the picture.
pub fn place(x: i32, y: i32, client_width: i32, width: u32, margin: i32, left: bool) -> (i32, i32) {
    let y = y + margin;
    if left {
        (x + margin, y)
    } else {
        (x + (client_width - width as i32 - margin).max(0), y)
    }
}

/// Premultiplied RGBA to the BGRA the layered window takes (the speedometer's panel).
pub fn bgra(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect()
}

/// Where the speedometer goes: the bottom right of the picture at (x, y), w x h, inset by margin.
pub fn bottom_right(x: i32, y: i32, w: i32, h: i32, width: u32, height: u32, margin: i32) -> (i32, i32) {
    (x + (w - width as i32 - margin).max(0), y + (h - height as i32 - margin).max(0))
}

#[cfg(windows)]
pub use imp::start;

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT, SIZE};
    use windows_sys::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        ClientToScreen, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, SelectObject,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumWindows, GWL_EXSTYLE, GetClientRect,
        GetForegroundWindow, GetWindowLongW, GetWindowThreadProcessId, IsIconic, IsWindow,
        IsWindowVisible, MSG, PM_REMOVE, PeekMessageW, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE,
        ShowWindow, TranslateMessage, ULW_ALPHA, UpdateLayeredWindow, WNDCLASSW, WS_EX_LAYERED,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    };

    use crate::log::line as log;

    /// Starts the overlay's thread.
    pub fn start() {
        if std::thread::Builder::new()
            .name("ghst-trainer-overlay".into())
            .spawn(run)
            .is_err()
        {
            log("overlay: its thread could not be started; the menu cannot be seen");
        }
    }

    /// The largest visible window of this process that is not a tool window (the overlay is one).
    fn game_window() -> Option<HWND> {
        struct Search {
            pid: u32,
            best: Option<(i64, HWND)>,
        }
        unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> i32 {
            // SAFETY: the search `game_window` passed, alive through `EnumWindows`.
            let search = unsafe { &mut *(data as *mut Search) };
            let mut pid = 0;
            // SAFETY: a window handle the system gave; queries only.
            unsafe {
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != search.pid
                    || IsWindowVisible(hwnd) == 0
                    || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
                {
                    return 1;
                }
                let mut r = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                GetClientRect(hwnd, &mut r);
                let area = i64::from(r.right - r.left) * i64::from(r.bottom - r.top);
                if area > 0 && search.best.is_none_or(|(a, _)| area > a) {
                    search.best = Some((area, hwnd));
                }
            }
            1
        }
        // SAFETY: a query of the own process's id.
        let mut search = Search {
            pid: unsafe { GetCurrentProcessId() },
            best: None,
        };
        // SAFETY: the callback above, with the search, which outlives the call.
        unsafe { EnumWindows(Some(each), &mut search as *mut Search as LPARAM) };
        search.best.map(|(_, hwnd)| hwnd)
    }

    /// Whether the window in front is one of this process's.
    fn in_front() -> bool {
        let mut pid = 0;
        // SAFETY: plain queries; no window in front gives process 0.
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
            pid == GetCurrentProcessId()
        }
    }

    /// The title's picture on the screen: top left, width, height.
    fn client(game: HWND) -> Option<(i32, i32, i32, i32)> {
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut origin = POINT { x: 0, y: 0 };
        // SAFETY: queries of a window of this process.
        let ok = unsafe {
            IsIconic(game) == 0
                && GetClientRect(game, &mut r) != 0
                && ClientToScreen(game, &mut origin) != 0
        };
        (ok && r.right > 0 && r.bottom > 0).then_some((origin.x, origin.y, r.right, r.bottom))
    }

    fn create() -> Option<HWND> {
        let class = windows_sys::w!("GhstTrainerOverlay");
        // SAFETY: a class of the system's default window procedure; the names are static.
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: class,
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                class,
                windows_sys::w!("GHST Trainer"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            (!hwnd.is_null()).then_some(hwnd)
        }
    }

    /// Shows `bgra` (`width` x `height`) at `at`; whether it could.
    fn show(hwnd: HWND, bgra: &[u8], width: u32, height: u32, at: (i32, i32), alpha: u8) -> bool {
        // SAFETY: a memory DC with a DIB of ours the size of the picture, freed below; the window is ours.
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return false;
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                // Top-down rows.
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(
                dc,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return false;
            }
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits.cast::<u8>(), bgra.len());
            let old = SelectObject(dc, bitmap);
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: alpha,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let to = POINT { x: at.0, y: at.1 };
            let size = SIZE {
                cx: width as i32,
                cy: height as i32,
            };
            let from = POINT { x: 0, y: 0 };
            let ok = UpdateLayeredWindow(
                hwnd,
                std::ptr::null_mut(),
                &to,
                &size,
                dc,
                &from,
                0,
                &blend,
                ULW_ALPHA,
            ) != 0;
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
            ok
        }
    }

    fn pump() {
        // SAFETY: this thread's own message queue.
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn run() {
        let Some(hwnd) = create() else {
            log("overlay: its window could not be made; the menu cannot be seen");
            return;
        };
        let mut game: Option<HWND> = None;
        let mut looked: Option<Instant> = None;
        let mut shown: Option<(u64, (i32, i32))> = None;
        // v0.5.4: the speedometer's own window, at the bottom right while the menu is closed.
        let speedo = create();
        let mut speedo_shown: Option<(String, u32, (i32, i32))> = None;
        let mut said = false;
        loop {
            pump();
            // SAFETY: a query of a handle, which may be stale.
            if game.is_none_or(|g| unsafe { IsWindow(g) } == 0)
                && looked.is_none_or(|t| t.elapsed() >= Duration::from_millis(500))
            {
                looked = Some(Instant::now());
                game = game_window();
                if game.is_some() && !said {
                    said = true;
                    log("overlay: the title's window found; F4 opens the menu");
                }
            }
            // Over another program (the title in the background) the menu is not shown.
            let picture = game.filter(|_| in_front()).and_then(client);
            let frame = picture.and_then(|(_, _, _, h)| leonida_menu::frame(h as u32));
            match (picture, frame) {
                (Some((x, y, w, _)), Some(frame)) => {
                    let margin = (leonida_menu::theme::Theme::CURRENT.margin * frame.layers.scale)
                        .round() as i32;
                    let at = super::place(
                        x,
                        y,
                        w,
                        frame.layers.width,
                        margin,
                        leonida_menu::knobs::menu_left(),
                    );
                    let at = (at.0 + frame.layers.slide, at.1);
                    if shown.is_none_or(|s| s != (frame.version, at)) {
                        let l = &frame.layers;
                        if show(hwnd, &super::compose(l), l.width, l.height, at, l.alpha) {
                            if shown.is_none() {
                                // SAFETY: our window.
                                unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
                            }
                            shown = Some((frame.version, at));
                        }
                    }
                }
                _ => {
                    if shown.take().is_some() {
                        // SAFETY: our window.
                        unsafe { ShowWindow(hwnd, SW_HIDE) };
                    }
                }
            }
            let panel = picture.and_then(|(_, _, _, h)| leonida_menu::speedo::frame(h as u32));
            match (picture, panel, speedo) {
                (Some((x, y, w, h)), Some(p), Some(sw)) => {
                    let margin = (leonida_menu::theme::Theme::CURRENT.margin * p.scale).round() as i32;
                    let at = super::bottom_right(x, y, w, h, p.width, p.height, margin);
                    let key = (p.number.clone(), p.scale.to_bits(), at);
                    if speedo_shown.as_ref() != Some(&key)
                        && show(sw, &super::bgra(&p.pixels), p.width, p.height, at, 255)
                    {
                        if speedo_shown.is_none() {
                            // SAFETY: our window.
                            unsafe { ShowWindow(sw, SW_SHOWNOACTIVATE) };
                        }
                        speedo_shown = Some(key);
                    }
                }
                (_, _, Some(sw)) if speedo_shown.take().is_some() => {
                    // SAFETY: our window.
                    unsafe { ShowWindow(sw, SW_HIDE) };
                }
                _ => {}
            }
            std::thread::sleep(Duration::from_millis(if shown.is_some() { 8 } else { 33 }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layers() -> Layers {
        // Two layers of 2 x 4: the unselected one red, the selected one blue, half transparent.
        let (w, h) = (2usize, 4usize);
        let mut pixels = Vec::new();
        for _ in 0..h {
            for _ in 0..w {
                pixels.extend_from_slice(&[128, 0, 0, 128]);
            }
            for _ in 0..w {
                pixels.extend_from_slice(&[0, 0, 128, 128]);
            }
        }
        Layers {
            width: w as u32,
            height: h as u32,
            pixels,
            rows_top: 1,
            row_height: 2,
            rows: 2,
            ..Layers::default()
        }
    }

    #[test]
    fn the_band_shows_the_selected_layer_in_bgra() {
        let l = layers();
        let out = compose(&l);
        assert_eq!(out.len(), 2 * 4 * 4);
        let row = |y: usize| &out[y * 8..y * 8 + 4];
        // Red as BGRA outside the band, blue on it (rows 1 and 2).
        assert_eq!(row(0), [0, 0, 128, 128]);
        assert_eq!(row(1), [128, 0, 0, 128]);
        assert_eq!(row(2), [128, 0, 0, 128]);
        assert_eq!(row(3), [0, 0, 128, 128]);
        let mut second = l.clone();
        second.highlight = 1;
        assert_eq!(&compose(&second)[3 * 8..3 * 8 + 4], [128, 0, 0, 128]);
        let mut empty = l;
        empty.rows = 0;
        assert!(
            compose(&empty)
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == [0, 0, 128, 128]),
            "no rows, no band"
        );
    }

    #[test]
    fn the_speedometer_sits_at_the_bottom_right_in_bgra() {
        assert_eq!(bottom_right(100, 50, 1920, 1080, 170, 110, 40), (100 + 1920 - 170 - 40, 50 + 1080 - 110 - 40));
        assert_eq!(bottom_right(0, 0, 100, 100, 170, 110, 40), (0, 0));
        assert_eq!(bgra(&[1, 2, 3, 4, 5, 6, 7, 8]), vec![3, 2, 1, 4, 7, 6, 5, 8]);
    }

    #[test]
    fn the_menu_sits_at_the_top_right() {
        assert_eq!(place(100, 50, 1920, 600, 40, false), (1380, 90));
        assert_eq!(place(100, 50, 1920, 600, 40, true), (140, 90));
        assert_eq!(
            place(0, 0, 400, 600, 40, false),
            (0, 40),
            "wider than the picture: at the left, still inset on y"
        );
    }

    /// A real menu painted with the dot font composes to a picture of its size.
    #[test]
    fn a_painted_menu_composes() {
        let mut app = leonida_menu::App::new(Box::new(leonida_menu::font::Dots));
        app.handle(leonida_menu::model::Input::Toggle);
        let l = app.repaint(1.0).unwrap();
        let out = compose(&l);
        assert_eq!(out.len(), (l.width * l.height * 4) as usize);
        assert!(out.as_chunks::<4>().0.iter().any(|p| p[3] != 0));
    }
}
