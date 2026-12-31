#![allow(dead_code, non_snake_case, non_camel_case_types)]

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI32, Ordering};

use crate::render::{PetKind, LEDGE_HANG_DEPTH};
use crate::settings::DEFAULT_TOP_CLEARANCE_PX;

static TOP_CLEARANCE_PX: AtomicI32 = AtomicI32::new(DEFAULT_TOP_CLEARANCE_PX);

pub fn set_top_clearance_px(clearance: i32) {
    TOP_CLEARANCE_PX.store(clearance, Ordering::Relaxed);
}

pub fn top_clearance_px() -> i32 {
    TOP_CLEARANCE_PX.load(Ordering::Relaxed)
}

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HMENU = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HICON = *mut c_void;
pub type BOOL = i32;
pub type UINT = u32;
pub type DWORD = u32;
pub type WORD = u16;
pub type BYTE = u8;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;

pub const WS_POPUP: DWORD = 0x80000000;
pub const WS_VISIBLE: DWORD = 0x10000000;

pub const WS_EX_TOPMOST: DWORD = 0x00000008;
pub const WS_EX_TRANSPARENT: DWORD = 0x00000020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x00000080;
pub const WS_EX_LAYERED: DWORD = 0x00080000;
pub const WS_EX_NOACTIVATE: DWORD = 0x08000000;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;

pub const GWL_EXSTYLE: i32 = -20;

pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_VREDRAW: UINT = 0x0001;
pub const CS_DBLCLKS: UINT = 0x0008;

pub const WM_NULL: UINT = 0x0000;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const VK_LBUTTON: i32 = 0x01;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_TRAYICON: UINT = 0x8001; // WM_APP + 1

pub const ULW_ALPHA: DWORD = 0x00000002;
pub const AC_SRC_OVER: BYTE = 0x00;
pub const AC_SRC_ALPHA: BYTE = 0x01;
pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;

pub const IDC_HAND: *const u16 = 32649 as *const u16;

pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;
pub const SPI_GETWORKAREA: UINT = 0x0030;

pub const DWMWA_EXTENDED_FRAME_BOUNDS: DWORD = 9;
pub const DWMWA_CLOAKED: DWORD = 14;

pub const MF_STRING: UINT = 0x00000000;
pub const MF_CHECKED: UINT = 0x00000008;
pub const MF_POPUP: UINT = 0x00000010;
pub const MF_SEPARATOR: UINT = 0x00000800;
pub const TPM_RETURNCMD: UINT = 0x0100;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;

pub const NIM_ADD: DWORD = 0x00000000;
pub const NIM_DELETE: DWORD = 0x00000002;
pub const NIF_MESSAGE: UINT = 0x00000001;
pub const NIF_ICON: UINT = 0x00000002;
pub const NIF_TIP: UINT = 0x00000004;

pub const HWND_TOPMOST: HWND = (-1isize) as HWND;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOACTIVATE: UINT = 0x0010;

pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut c_void = (-4isize) as *mut c_void;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;
pub type WNDENUMPROC = unsafe extern "system" fn(HWND, LPARAM) -> BOOL;

// Menu Command IDs
pub const CMD_MODE_PERCH: u32 = 201;
pub const CMD_MODE_FLY: u32 = 202;

pub const CMD_PET_BASE: u32 = 300;
pub const CMD_COUNT_1: u32 = 401;
pub const CMD_COUNT_2: u32 = 402;
pub const CMD_COUNT_3: u32 = 403;
pub const CMD_COUNT_4: u32 = 404;
pub const CMD_COUNT_5: u32 = 405;
pub const CMD_COUNT_8: u32 = 408;
pub const CMD_COUNT_12: u32 = 412;
pub const CMD_COUNT_15: u32 = 415;
pub const CMD_MIX_SPECIES: u32 = 420;
pub const CMD_REROLL_GROUP: u32 = 421;
pub const CMD_AUTO_REROLL: u32 = 422;

pub const CMD_TAKE_OFF: u32 = 101;
pub const CMD_FIND_PERCH: u32 = 102;
pub const CMD_CYCLE_COLOR: u32 = 103;
pub const CMD_PAUSE: u32 = 104;
pub const CMD_EXIT: u32 = 105;
pub const CMD_FEED: u32 = 106;
pub const CMD_CYCLE_MONKEY: u32 = 107;
pub const CMD_TRICYCLE_MONKEY: u32 = 108;
pub const CMD_ROLL: u32 = 109;
pub const CMD_EDGE_ACTION: u32 = 110;
pub const CMD_EDGE_BRANCH: u32 = 111;
pub const CMD_EDGE_BASE: u32 = 430;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RECT {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    pub fn intersects_horiz_band(&self, x0: i32, x1: i32, y0: i32, y1: i32) -> bool {
        self.left < x1 && self.right > x0 && self.top < y1 && self.bottom > y0
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default)]
struct MonitorInfo {
    size: DWORD,
    bounds: RECT,
    work: RECT,
    flags: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
    pub lPrivate: DWORD,
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub BlendOp: BYTE,
    pub BlendFlags: BYTE,
    pub SourceConstantAlpha: BYTE,
    pub AlphaFormat: BYTE,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct RGBQUAD {
    pub rgbBlue: BYTE,
    pub rgbGreen: BYTE,
    pub rgbRed: BYTE,
    pub rgbReserved: BYTE,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: BOOL,
    pub xHotspot: DWORD,
    pub yHotspot: DWORD,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: UINT,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn GetTickCount64() -> u64;
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDpiAwarenessContext(value: *mut c_void) -> BOOL;
    fn MonitorFromWindow(hwnd: HWND, flags: DWORD) -> *mut c_void;
    fn MonitorFromPoint(point: POINT, flags: DWORD) -> *mut c_void;
    fn GetMonitorInfoW(monitor: *mut c_void, info: *mut MonitorInfo) -> BOOL;
    fn EnumDisplayMonitors(
        dc: HDC,
        clip: *const RECT,
        callback: unsafe extern "system" fn(*mut c_void, HDC, *mut RECT, LPARAM) -> BOOL,
        data: LPARAM,
    ) -> BOOL;
    pub fn RegisterClassExW(lpWndClass: *const WNDCLASSEXW) -> WORD;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *mut c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: DWORD,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn SystemParametersInfoW(uiAction: UINT, uiParam: UINT, pvParam: *mut c_void, fWinIni: UINT) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn GetAsyncKeyState(vKey: i32) -> i16;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: UINT,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> i32;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;

    pub fn EnumWindows(lpEnumFunc: WNDENUMPROC, lParam: LPARAM) -> BOOL;
    pub fn IsWindow(hWnd: HWND) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
    fn IsZoomed(hwnd: HWND) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowLongW(hWnd: HWND, nIndex: i32) -> i32;
    pub fn GetClassNameW(hWnd: HWND, lpClassName: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: *mut c_void,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn CreateBitmap(
        nWidth: i32,
        nHeight: i32,
        nPlanes: UINT,
        nBitCount: UINT,
        lpBits: *const c_void,
    ) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmGetWindowAttribute(
        hwnd: HWND,
        dwAttribute: DWORD,
        pvAttribute: *mut c_void,
        cbAttribute: DWORD,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *const NOTIFYICONDATAW) -> BOOL;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn enable_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn get_work_area() -> RECT {
    let mut rc = RECT::default();
    unsafe {
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut RECT as *mut c_void, 0) != 0 {
            return rc;
        }
        RECT {
            left: GetSystemMetrics(SM_XVIRTUALSCREEN),
            top: GetSystemMetrics(SM_YVIRTUALSCREEN),
            right: GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN),
            bottom: GetSystemMetrics(SM_YVIRTUALSCREEN) + GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

fn monitor_info(monitor: *mut c_void) -> Option<MonitorInfo> {
    let mut info = MonitorInfo {
        size: size_of::<MonitorInfo>() as DWORD,
        ..MonitorInfo::default()
    };
    (unsafe { GetMonitorInfoW(monitor, &mut info) } != 0).then_some(info)
}

pub fn work_area_at(x: i32, y: i32) -> RECT {
    const MONITOR_DEFAULTTONEAREST: DWORD = 2;
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor_info(monitor).map_or_else(get_work_area, |info| info.work)
}

fn monitors() -> Vec<MonitorInfo> {
    unsafe extern "system" fn collect(
        monitor: *mut c_void, _: HDC, _: *mut RECT, data: LPARAM,
    ) -> BOOL {
        if let Some(info) = monitor_info(monitor) {
            let monitors = unsafe { &mut *(data as *mut Vec<MonitorInfo>) };
            monitors.push(info);
        }
        1
    }

    let mut monitors = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), collect, &mut monitors as *mut Vec<MonitorInfo> as LPARAM); }
    monitors
}

pub fn monitor_bounds() -> Vec<RECT> {
    let mut bounds: Vec<_> = monitors().into_iter().map(|monitor| monitor.bounds).collect();
    if bounds.is_empty() {
        bounds.push(get_virtual_screen());
    }
    bounds.sort_unstable_by_key(|area| (area.left, area.top, area.right, area.bottom));
    bounds
}

pub fn fullscreen_rdp_areas() -> Vec<RECT> {
    unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
        const GWL_STYLE: i32 = -16;
        const WS_CAPTION: DWORD = 0x00C00000;
        if unsafe { IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 }
            || get_class_name(hwnd) != "TscShellContainerClass"
            || unsafe { GetWindowLongW(hwnd, GWL_STYLE) as DWORD } & WS_CAPTION == WS_CAPTION
            || is_window_cloaked(hwnd)
        {
            return 1;
        }
        if let Some(rect) = get_visual_rect(hwnd) {
            unsafe { &mut *(data as *mut Vec<RECT>) }.push(rect);
        }
        1
    }

    let mut windows = Vec::new();
    unsafe { EnumWindows(collect, &mut windows as *mut Vec<RECT> as LPARAM); }
    if windows.is_empty() {
        return Vec::new();
    }
    let mut areas: Vec<_> = monitors().into_iter().map(|monitor| monitor.bounds)
        .filter(|&bounds| windows.iter().any(|&window| covers_display(window, bounds)))
        .collect();
    areas.sort_unstable_by_key(|area| (area.left, area.top, area.right, area.bottom));
    areas
}

pub fn maximized_window_areas() -> Vec<RECT> {
    unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
        if unsafe {
            IsZoomed(hwnd) == 0 || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0
                || GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD & WS_EX_TOOLWINDOW != 0
        } || is_window_cloaked(hwnd)
        {
            return 1;
        }
        if let Some(monitor) = monitor_info(unsafe { MonitorFromWindow(hwnd, 0) }) {
            unsafe { &mut *(data as *mut Vec<RECT>) }.push(monitor.bounds);
        }
        1
    }

    let mut areas: Vec<RECT> = Vec::new();
    unsafe { EnumWindows(collect, &mut areas as *mut Vec<RECT> as LPARAM); }
    areas.sort_unstable_by_key(|area| (area.left, area.top, area.right, area.bottom));
    areas.dedup();
    areas
}

pub fn fullscreen_window_areas() -> Vec<RECT> {
    unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
        const GWL_STYLE: i32 = -16;
        const WS_CAPTION: DWORD = 0x00C00000;
        let ex_style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD };
        if unsafe { IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 }
            || (ex_style & (WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT)) != 0
            || is_window_cloaked(hwnd)
        {
            return 1;
        }
        let class = get_class_name(hwnd);
        if matches!(
            class.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Windows.UI.Core.CoreWindow"
                | "CEF-OSC-WIDGET"
                | "EdgeUiInputTopWndClass"
        ) || class.starts_with("BirdPet")
        {
            return 1;
        }
        let Some(rect) = get_visual_rect(hwnd) else {
            return 1;
        };
        let Some(monitor) = monitor_info(unsafe { MonitorFromWindow(hwnd, 0) }) else {
            return 1;
        };
        if !covers_display(rect, monitor.bounds) {
            return 1;
        }
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) as DWORD };
        let borderless = (style & WS_CAPTION) != WS_CAPTION;
        let covers_taskbar = monitor.work.bottom < monitor.bounds.bottom - 4
            || monitor.work.top > monitor.bounds.top + 4
            || monitor.work.left > monitor.bounds.left + 4
            || monitor.work.right < monitor.bounds.right - 4;
        if borderless || covers_taskbar {
            unsafe { &mut *(data as *mut Vec<RECT>) }.push(monitor.bounds);
        }
        1
    }

    let mut areas: Vec<RECT> = Vec::new();
    unsafe { EnumWindows(collect, &mut areas as *mut Vec<RECT> as LPARAM); }
    areas.sort_unstable_by_key(|area| (area.left, area.top, area.right, area.bottom));
    areas.dedup();
    areas
}

fn covers_display(window: RECT, bounds: RECT) -> bool {
    window.left <= bounds.left + 1 && window.top <= bounds.top + 1
        && window.right >= bounds.right - 1 && window.bottom >= bounds.bottom - 1
}

pub fn adjacent_work_area(x: i32, y: i32, right: bool) -> Option<(i32, RECT)> {
    struct Search {
        source: RECT,
        right: bool,
        result: Option<(i32, RECT)>,
    }

    unsafe extern "system" fn visit(
        monitor: *mut c_void,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let search = unsafe { &mut *(data as *mut Search) };
        if let Some(info) = monitor_info(monitor) {
            let bounds = info.bounds;
            let shares_edge = if search.right {
                bounds.left == search.source.right
            } else {
                bounds.right == search.source.left
            };
            if shares_edge && bounds.top < search.source.bottom && bounds.bottom > search.source.top {
                let entry = if search.right { info.work.left } else { info.work.right - 1 };
                if search.result.is_none_or(|(_, work)| {
                    (info.work.bottom - search.source.bottom).abs()
                        < (work.bottom - search.source.bottom).abs()
                }) {
                    search.result = Some((entry, info.work));
                }
            }
        }
        1
    }

    let source = monitor_info(unsafe { MonitorFromPoint(POINT { x, y }, 2) })?;
    let mut search = Search { source: source.bounds, right, result: None };
    unsafe { EnumDisplayMonitors(null_mut(), null(), visit, &mut search as *mut Search as LPARAM) };
    search.result
}

pub fn get_virtual_screen() -> RECT {
    unsafe {
        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        RECT {
            left,
            top,
            right: left + w,
            bottom: top + h,
        }
    }
}

pub fn get_visual_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        if IsWindow(hwnd) == 0 {
            return None;
        }
        let mut rc = RECT::default();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rc as *mut RECT as *mut c_void,
            size_of::<RECT>() as DWORD,
        );
        if hr == 0 && rc.width() > 0 && rc.height() > 0 {
            return Some(rc);
        }
        if GetWindowRect(hwnd, &mut rc) != 0 && rc.width() > 0 && rc.height() > 0 {
            return Some(rc);
        }
        None
    }
}

pub fn is_window_cloaked(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked: DWORD = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut DWORD as *mut c_void,
            size_of::<DWORD>() as DWORD,
        );
        hr == 0 && cloaked != 0
    }
}

fn get_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

#[derive(Copy, Clone, Debug)]
pub struct PerchTarget {
    pub hwnd: HWND,
    pub rect: RECT,
    pub safe_left: i32,
    pub safe_right: i32,
    pub y: i32,
    pub is_taskbar: bool,
    pub hanging: bool,
    pub monitor: usize,
}

struct EnumState {
    self_hwnd: HWND,
    occluders: Vec<RECT>,
    targets: Vec<PerchTarget>,
    hanging: bool,
}

fn standing_title_has_room(rect: RECT, work: RECT) -> bool {
    if rect.top >= work.top + top_clearance_px() {
        return true;
    }
    if rect.top < work.top - 1 {
        return false;
    }
    const EDGE_HEADROOM: i32 = 50;
    rect.top - work.top >= EDGE_HEADROOM
        && crate::edge::active_work_area(rect.left + rect.width() / 2, rect.top).is_some()
}

fn hanging_clearance(rect: RECT, work: RECT) -> bool {
    rect.top >= work.top && rect.top + LEDGE_HANG_DEPTH as i32 + 7 <= rect.bottom.min(work.bottom)
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam as *mut EnumState);

    if hwnd == state.self_hwnd {
        return 1;
    }
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }
    if is_window_cloaked(hwnd) {
        return 1;
    }

    let Some(rc) = get_visual_rect(hwnd) else {
        return 1;
    };

    if rc.width() < 120 || rc.height() < 60 {
        return 1;
    }

    let class = get_class_name(hwnd);
    if class == "Progman" || class == "WorkerW" || class == "Windows.UI.Core.CoreWindow" {
        return 1;
    }

    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD;
    let is_tool = (ex_style & WS_EX_TOOLWINDOW) != 0;
    let has_title = GetWindowTextLengthW(hwnd) > 0;
    let monitor = MonitorFromWindow(hwnd, 0);
    let work = monitor_info(monitor).map_or_else(get_work_area, |info| info.work);

    let enough_space = if state.hanging {
        hanging_clearance(rc, work)
    } else {
        standing_title_has_room(rc, work) && rc.top <= work.bottom - 40
    };
    if !is_tool
        && has_title
        && rc.width() >= 220
        && !monitor.is_null()
        && enough_space
    {
        let safe_left = (rc.left + 44).max(work.left + 44);
        let safe_right = (rc.right - 155).min(work.right - 44);
        if safe_right - safe_left >= 50 {
            let mut found_open_spot = false;
            let mut sample_x = safe_left + 20;
            let (band_top, band_bottom) = perch_band(rc.top, state.hanging, 40);
            while sample_x <= safe_right - 20 {
                let blocked = state.occluders.iter().any(|occ| {
                    occ.intersects_horiz_band(sample_x - 22, sample_x + 22, band_top, band_bottom)
                });
                if !blocked {
                    found_open_spot = true;
                    break;
                }
                sample_x += 36;
            }
            if found_open_spot {
                state.targets.push(PerchTarget {
                    hwnd,
                    rect: rc,
                    safe_left,
                    safe_right,
                    y: rc.top,
                    is_taskbar: false,
                    hanging: state.hanging,
                    monitor: monitor as usize,
                });
            }
        }
    }

    if !is_tool && class != "Shell_TrayWnd" {
        state.occluders.push(rc);
    }

    1
}

pub fn find_perch_targets(self_hwnd: HWND) -> Vec<PerchTarget> {
    find_ledge_targets(self_hwnd, false)
}

pub fn find_ledge_targets(self_hwnd: HWND, hanging: bool) -> Vec<PerchTarget> {
    let work_area = get_work_area();
    let mut state = EnumState {
        self_hwnd,
        occluders: Vec::with_capacity(32),
        targets: Vec::with_capacity(16),
        hanging,
    };

    unsafe {
        EnumWindows(enum_windows_cb, &mut state as *mut EnumState as LPARAM);

        let cls = to_wide("Shell_TrayWnd");
        let tb = FindWindowW(cls.as_ptr(), null());
        if !tb.is_null() {
            if let Some(rc) = get_visual_rect(tb) {
                if rc.width() > 300 && rc.top >= work_area.top + 100 {
                    state.targets.push(PerchTarget {
                        hwnd: tb,
                        rect: rc,
                        safe_left: rc.left + 80,
                        safe_right: rc.right - 220,
                        y: rc.top,
                        is_taskbar: true,
                        hanging: false,
                        monitor: MonitorFromWindow(tb, 0) as usize,
                    });
                }
            }
        }
    }

    state.targets
}

pub fn pick_unoccluded_x(self_hwnd: HWND, target: &PerchTarget, preferred_x: i32) -> Option<i32> {
    pick_perch_x(self_hwnd, target, preferred_x, |_| true)
}

pub fn pick_perch_x(
    self_hwnd: HWND,
    target: &PerchTarget,
    preferred_x: i32,
    available: impl Fn(i32) -> bool,
) -> Option<i32> {
    let occluders = if target.is_taskbar {
        Vec::new()
    } else {
        collect_occluders_above(self_hwnd, target.hwnd)
    };
    let clamped = preferred_x.clamp(target.safe_left, target.safe_right);
    let (band_top, band_bottom) = perch_band(target.y, target.hanging, 38);

    let mut delta = 0;
    let width = target.safe_right - target.safe_left;
    while delta <= width + 24 {
        for cand in [(clamped + delta).min(target.safe_right), (clamped - delta).max(target.safe_left)] {
            if available(cand) && !occluders.iter().any(|occ| {
                occ.intersects_horiz_band(cand - 22, cand + 22, band_top, band_bottom)
            }) {
                return Some(cand);
            }
        }
        delta += 24;
    }
    None
}

struct AboveState {
    self_hwnd: HWND,
    target_hwnd: HWND,
    occluders: Vec<RECT>,
}

unsafe extern "system" fn collect_above_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam as *mut AboveState);
    if hwnd == state.target_hwnd {
        return 0;
    }
    if hwnd == state.self_hwnd {
        return 1;
    }
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || is_window_cloaked(hwnd) {
        return 1;
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD;
    if (ex_style & WS_EX_TOOLWINDOW) != 0 {
        return 1;
    }
    let class = get_class_name(hwnd);
    if class == "Progman" || class == "WorkerW" || class == "Shell_TrayWnd" {
        return 1;
    }
    if let Some(rc) = get_visual_rect(hwnd) {
        if state.target_hwnd.is_null() || (rc.width() >= 100 && rc.height() >= 50) {
            state.occluders.push(rc);
        }
    }
    1
}

pub fn edge_obstacles() -> Vec<RECT> {
    // Null target walks the entire Z order. Pet overlays are tool windows.
    collect_occluders_above(std::ptr::null_mut(), std::ptr::null_mut())
}

fn collect_occluders_above(self_hwnd: HWND, target_hwnd: HWND) -> Vec<RECT> {
    let mut state = AboveState {
        self_hwnd,
        target_hwnd,
        occluders: Vec::with_capacity(16),
    };
    unsafe {
        EnumWindows(collect_above_cb, &mut state as *mut AboveState as LPARAM);
    }
    state.occluders
}

pub fn climb_path_clear(self_hwnd: HWND, target_hwnd: HWND, from: (i32, i32), to: (i32, i32)) -> bool {
    !collect_occluders_above(self_hwnd, target_hwnd).iter().any(|occ| {
        occ.intersects_horiz_band(from.0.min(to.0) - 12, from.0.max(to.0) + 12,
            from.1.min(to.1) - 8, from.1.max(to.1) + 3)
    })
}

fn perch_band(y: i32, hanging: bool, standing_headroom: i32) -> (i32, i32) {
    if hanging { (y - 2, y + LEDGE_HANG_DEPTH as i32 + 7) } else { (y - standing_headroom, y + 6) }
}

pub fn validate_perch(self_hwnd: HWND, target_hwnd: HWND, is_taskbar: bool, bird_x: i32) -> Option<RECT> {
    validate_ledge(self_hwnd, target_hwnd, is_taskbar, false, bird_x)
}

pub fn validate_hanging_ledge(self_hwnd: HWND, target_hwnd: HWND, bird_x: i32) -> Option<RECT> {
    validate_ledge(self_hwnd, target_hwnd, false, true, bird_x)
}

fn validate_ledge(self_hwnd: HWND, target_hwnd: HWND, is_taskbar: bool, hanging: bool, bird_x: i32) -> Option<RECT> {
    unsafe {
        if IsWindow(target_hwnd) == 0
            || IsWindowVisible(target_hwnd) == 0
            || IsIconic(target_hwnd) != 0
            || is_window_cloaked(target_hwnd)
        {
            return None;
        }
    }
    let rc = get_visual_rect(target_hwnd)?;
    let work = if is_taskbar {
        work_area_at(bird_x, rc.top)
    } else {
        let monitor = unsafe { MonitorFromWindow(target_hwnd, 0) };
        monitor_info(monitor).map_or_else(|| work_area_at(bird_x, rc.top), |info| info.work)
    };
    let enough_space = if hanging {
        hanging_clearance(rc, work) && (work.left + 22..=work.right - 22).contains(&bird_x)
    } else if is_taskbar {
        rc.top >= work.top + 44 && rc.top <= work.bottom + 8
    } else {
        standing_title_has_room(rc, work) && rc.top <= work.bottom + 8
    };
    if !enough_space {
        return None;
    }
    if !is_taskbar {
        let occluders = collect_occluders_above(self_hwnd, target_hwnd);
        let (band_top, band_bottom) = perch_band(rc.top, hanging, 28);
        let covered = occluders
            .iter()
            .any(|occ| occ.intersects_horiz_band(bird_x - 18, bird_x + 18, band_top, band_bottom));
        if covered {
            return None;
        }
    }
    Some(rc)
}

pub struct LayeredSurface {
    pub width: i32,
    pub height: i32,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
}

impl LayeredSurface {
    pub fn new(width: i32, height: i32) -> Self {
        unsafe {
            let screen_dc = GetDC(null_mut());
            let mem_dc = CreateCompatibleDC(screen_dc);
            let mut bmi: BITMAPINFO = zeroed();
            bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
            bmi.bmiHeader.biWidth = width;
            bmi.bmiHeader.biHeight = -height;
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB;

            let mut bits: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old_obj = SelectObject(mem_dc, bitmap);
            ReleaseDC(null_mut(), screen_dc);

            Self {
                width,
                height,
                mem_dc,
                bitmap,
                old_obj,
                bits: bits as *mut u8,
            }
        }
    }

    pub fn pixels_mut(&mut self) -> &mut [u8] {
        let len = (self.width * self.height * 4) as usize;
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }

    pub fn present(&self, hwnd: HWND, x: i32, y: i32) {
        self.present_height(hwnd, x, y, self.height);
    }

    pub fn present_height(&self, hwnd: HWND, x: i32, y: i32, height: i32) {
        unsafe {
            let screen_dc = GetDC(null_mut());
            let pt_dst = POINT { x, y };
            let size = SIZE {
                cx: self.width,
                cy: height,
            };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(
                hwnd,
                screen_dc,
                &pt_dst,
                &size,
                self.mem_dc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
            ReleaseDC(null_mut(), screen_dc);
        }
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.mem_dc, self.old_obj);
            DeleteObject(self.bitmap);
            DeleteDC(self.mem_dc);
        }
    }
}

/// Create a 32x32 ARGB HICON from a raw BGRA pixel slice (32*32*4 bytes).
pub fn create_argb_icon(size: i32, bgra: &[u8]) -> HICON {
    unsafe {
        let screen_dc = GetDC(null_mut());
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
        bmi.bmiHeader.biWidth = size;
        bmi.bmiHeader.biHeight = -size;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits: *mut c_void = null_mut();
        let hbm_color = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if !bits.is_null() {
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
        }
        let mask_bytes = vec![0u8; ((size * size) / 8) as usize];
        let hbm_mask = CreateBitmap(size, size, 1, 1, mask_bytes.as_ptr() as *const c_void);

        let info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let hicon = CreateIconIndirect(&info);

        DeleteObject(hbm_color);
        DeleteObject(hbm_mask);
        ReleaseDC(null_mut(), screen_dc);
        hicon
    }
}

pub struct TrayIcon {
    hwnd: HWND,
    id: UINT,
    hicon: HICON,
}

impl TrayIcon {
    pub fn add(hwnd: HWND, hicon: HICON, tip: &str) -> Self {
        unsafe {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hWnd = hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAYICON;
            nid.hIcon = hicon;
            let wide = to_wide(tip);
            let n = wide.len().min(nid.szTip.len() - 1);
            nid.szTip[..n].copy_from_slice(&wide[..n]);
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
        Self { hwnd, id: 1, hicon }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hWnd = self.hwnd;
            nid.uID = self.id;
            Shell_NotifyIconW(NIM_DELETE, &nid);
            if !self.hicon.is_null() {
                DestroyIcon(self.hicon);
            }
        }
    }
}

pub struct MenuState<'a> {
    pub edge_enabled: bool,
    pub show_edge_action: bool,
    pub paused: bool,
    pub border_only: bool,
    pub pet_idx: usize,
    pub pet_names: &'a [&'a str],
    pub pet_count: usize,
    pub mix_species: bool,
    pub auto_reroll: bool,
    pub show_color: bool,
    pub show_cycle: bool,
    pub show_monkey_cycle: bool,
    pub color_name: &'a str,
}

pub fn show_context_menu(hwnd: HWND, st: &MenuState<'_>) -> u32 {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return 0;
        }

        // --- Expandable submenus first ---

        // Submenu: Kịch bản
        let pet_menu = CreatePopupMenu();
        for (i, name) in st.pet_names.iter().enumerate() {
            let kind = PetKind::from_index(i);
            if (kind != PetKind::Bird && PetKind::FOREST.contains(&kind))
                || (kind != PetKind::Horse && PetKind::MEADOW.contains(&kind))
                || (kind != PetKind::Dragon && PetKind::CYBERPUNK.contains(&kind))
                || (kind != PetKind::Chicken && PetKind::FARM.contains(&kind))
                || (kind != PetKind::Skeleton && PetKind::GRAVEYARD.contains(&kind))
                || (kind != PetKind::Spaceship && PetKind::SPACE.contains(&kind))
                || (kind != PetKind::Penguin && PetKind::SNOW.contains(&kind))
                || (kind != PetKind::Crab && PetKind::BEACH.contains(&kind)) {
                continue;
            }
            let flags = MF_STRING | if !st.mix_species && i == st.pet_idx { MF_CHECKED } else { 0 };
            let w = to_wide(name);
            AppendMenuW(pet_menu, flags, (CMD_PET_BASE + i as u32) as usize, w.as_ptr());
        }
        let pet_title = to_wide("Kịch bản");
        AppendMenuW(menu, MF_POPUP, pet_menu as usize, pet_title.as_ptr());

        // Submenu: Số lượng
        let count_menu = CreatePopupMenu();
        for &(n, cmd_id) in &[
            (1usize, CMD_COUNT_1),
            (2, CMD_COUNT_2),
            (3, CMD_COUNT_3),
            (4, CMD_COUNT_4),
            (5, CMD_COUNT_5),
            (8, CMD_COUNT_8),
            (12, CMD_COUNT_12),
            (15, CMD_COUNT_15),
        ] {
            let flags = MF_STRING | if st.pet_count == n { MF_CHECKED } else { 0 };
            let w = to_wide(&format!("{} con", n));
            AppendMenuW(count_menu, flags, cmd_id as usize, w.as_ptr());
        }
        AppendMenuW(count_menu, MF_SEPARATOR, 0, null());
        let w_mix = to_wide("Ngẫu nhiên nhiều loài");
        AppendMenuW(
            count_menu,
            MF_STRING | if st.mix_species { MF_CHECKED } else { 0 },
            CMD_MIX_SPECIES as usize,
            w_mix.as_ptr(),
        );
        let count_title = to_wide(&format!("Số lượng ({} con)", st.pet_count));
        AppendMenuW(menu, MF_POPUP, count_menu as usize, count_title.as_ptr());

        // Submenu: Chế độ
        let mode_menu = CreatePopupMenu();
        let w_border = to_wide("Chỉ di chuyển trong viền");
        let w_free = to_wide("Di chuyển tự do");
        AppendMenuW(
            mode_menu,
            MF_STRING | if st.border_only { MF_CHECKED } else { 0 },
            CMD_MODE_FLY as usize,
            w_border.as_ptr(),
        );
        AppendMenuW(
            mode_menu,
            MF_STRING | if !st.border_only { MF_CHECKED } else { 0 },
            CMD_MODE_PERCH as usize,
            w_free.as_ptr(),
        );
        let mode_title = to_wide("Chế độ");
        AppendMenuW(menu, MF_POPUP, mode_menu as usize, mode_title.as_ptr());

        // Submenu: Screen edges
        let edge_menu = CreatePopupMenu();
        for &(enabled, id, label) in &[
            (true, CMD_EDGE_BASE + 1, "Bật"),
            (false, CMD_EDGE_BASE, "Tắt"),
        ] {
            let flags = MF_STRING | if enabled == st.edge_enabled { MF_CHECKED } else { 0 };
            let label = to_wide(label);
            AppendMenuW(edge_menu, flags, id as usize, label.as_ptr());
        }
        if st.show_edge_action {
            AppendMenuW(edge_menu, MF_SEPARATOR, 0, null());
            let label = to_wide("Climb / swing now");
            AppendMenuW(edge_menu, MF_STRING, CMD_EDGE_ACTION as usize, label.as_ptr());
        }
        let edge_label = to_wide("Screen edges");
        AppendMenuW(menu, MF_POPUP, edge_menu as usize, edge_label.as_ptr());

        // --- Direct click actions below ---
        AppendMenuW(menu, MF_SEPARATOR, 0, null());

        let w_reroll = to_wide("Đổi ngẫu nhiên nhân vật trong nhóm");
        AppendMenuW(menu, MF_STRING, CMD_REROLL_GROUP as usize, w_reroll.as_ptr());

        let w_auto_reroll = to_wide("Tự động đổi nhân vật (mỗi 20 phút)");
        AppendMenuW(
            menu,
            MF_STRING | if st.auto_reroll { MF_CHECKED } else { 0 },
            CMD_AUTO_REROLL as usize,
            w_auto_reroll.as_ptr(),
        );

        if st.show_cycle {
            let label = to_wide("Chạy xe đạp");
            AppendMenuW(menu, MF_STRING, CMD_CYCLE_MONKEY as usize, label.as_ptr());
        }
        if st.show_monkey_cycle {
            let label = to_wide("Chạy xe ba bánh");
            AppendMenuW(menu, MF_STRING, CMD_TRICYCLE_MONKEY as usize, label.as_ptr());
        }

        if st.show_color {
            let label = if st.pet_count > 1 {
                "Đổi màu ngẫu nhiên".to_owned()
            } else {
                format!("Đổi màu ({})", st.color_name)
            };
            let w_color = to_wide(&label);
            AppendMenuW(menu, MF_STRING, CMD_CYCLE_COLOR as usize, w_color.as_ptr());
        }

        AppendMenuW(menu, MF_SEPARATOR, 0, null());

        let w_pause = to_wide(if st.paused { "Tiếp tục" } else { "Tạm dừng" });
        AppendMenuW(menu, MF_STRING, CMD_PAUSE as usize, w_pause.as_ptr());

        let w_exit = to_wide("Thoát");
        AppendMenuW(menu, MF_STRING, CMD_EXIT as usize, w_exit.as_ptr());

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        cmd as u32
    }
}
