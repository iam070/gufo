#![allow(non_snake_case)]

use std::ffi::c_void;

pub type Handle = *mut c_void;
pub type WndProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
pub const LWA_ALPHA: u32 = 0x0000_0002;
pub const TRANSPARENT: i32 = 1;
pub const HWND_TOPMOST: Handle = -1isize as Handle;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;

pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_HOTKEY: u32 = 0x0312;
pub const TME_LEAVE: u32 = 0x0000_0002;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_NOREPEAT: u32 = 0x4000;
pub const GWLP_USERDATA: i32 = -21;

pub const FW_BOLD: i32 = 700;
pub const DEFAULT_CHARSET: u32 = 1;
pub const OUT_TT_PRECIS: u32 = 4;
pub const CLIP_DEFAULT_PRECIS: u32 = 0;
pub const DEFAULT_QUALITY: u32 = 0;
pub const DEFAULT_PITCH: u32 = 0;
pub const FF_DONTCARE: u32 = 0;
pub const PS_SOLID: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

#[repr(C)]
pub struct MonitorInfo {
    pub cb_size: u32,
    pub monitor: Rect,
    pub work: Rect,
    pub flags: u32,
}

#[repr(C)]
pub struct PaintStruct {
    pub hdc: Handle,
    pub erase: i32,
    pub paint: Rect,
    pub restore: i32,
    pub inc_update: i32,
    pub reserved: [u8; 32],
}

#[repr(C)]
pub struct Message {
    pub hwnd: Handle,
    pub message: u32,
    pub w_param: usize,
    pub l_param: isize,
    pub time: u32,
    pub point: Point,
}

#[repr(C)]
pub struct WindowClassExW {
    pub cb_size: u32,
    pub style: u32,
    pub window_proc: WndProc,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu_name: *const u16,
    pub class_name: *const u16,
    pub icon_small: Handle,
}

#[repr(C)]
pub struct TrackMouseEvent {
    pub cb_size: u32,
    pub flags: u32,
    pub hwnd: Handle,
    pub hover_time: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(class: *const WindowClassExW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: *mut c_void,
    ) -> Handle;
    fn GetMessageW(msg: *mut Message, hwnd: Handle, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Message) -> i32;
    fn DispatchMessageW(msg: *const Message) -> i32;
    fn PostQuitMessage(code: i32);
    fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn GetClientRect(hwnd: Handle, rect: *mut Rect) -> i32;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32)
    -> i32;
    fn BeginPaint(hwnd: Handle, paint: *mut PaintStruct) -> Handle;
    fn EndPaint(hwnd: Handle, paint: *const PaintStruct) -> i32;
    fn InvalidateRect(hwnd: Handle, rect: *const Rect, erase: i32) -> i32;
    fn SetTimer(hwnd: Handle, id: usize, elapsed: u32, proc: Option<WndProc>) -> usize;
    fn KillTimer(hwnd: Handle, id: usize) -> i32;
    fn TrackMouseEvent(event: *mut TrackMouseEvent) -> i32;
    fn RegisterHotKey(hwnd: Handle, id: i32, modifiers: u32, key: u32) -> i32;
    fn UnregisterHotKey(hwnd: Handle, id: i32) -> i32;
    fn MonitorFromWindow(hwnd: Handle, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
    fn SetLayeredWindowAttributes(hwnd: Handle, key: u32, alpha: u8, flags: u32) -> i32;
    fn SetWindowLongPtrW(hwnd: Handle, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: Handle, index: i32) -> isize;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(color: u32) -> Handle;
    fn CreateFontW(
        height: i32,
        width: i32,
        escape: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        output_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Handle;
    fn CreatePen(style: i32, width: i32, color: u32) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn SelectObject(hdc: Handle, object: Handle) -> Handle;
    fn SetTextColor(hdc: Handle, color: u32) -> i32;
    fn SetBkMode(hdc: Handle, mode: i32) -> i32;
    fn TextOutW(hdc: Handle, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    fn FillRect(hdc: Handle, rect: *const Rect, brush: Handle) -> i32;
    fn MoveToEx(hdc: Handle, x: i32, y: i32, old: *mut Point) -> i32;
    fn LineTo(hdc: Handle, x: i32, y: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn color(red: u8, green: u8, blue: u8) -> u32 {
    u32::from(red) | (u32::from(green) << 8) | (u32::from(blue) << 16)
}

pub struct Fonts {
    pub small: Handle,
    pub normal: Handle,
    pub big: Handle,
    pub huge: Handle,
    pub background: Handle,
    pub card: Handle,
    pub cyan: Handle,
    pub green: Handle,
    pub amber: Handle,
    pub dim: Handle,
}

impl Fonts {
    pub fn new() -> Self {
        let face = wide("Segoe UI");
        let font = |height: i32, weight: i32| unsafe {
            CreateFontW(
                -height,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_TT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                DEFAULT_QUALITY,
                DEFAULT_PITCH | FF_DONTCARE,
                face.as_ptr(),
            )
        };
        Self {
            small: font(13, 400),
            normal: font(16, 400),
            big: font(23, FW_BOLD),
            huge: font(38, FW_BOLD),
            background: unsafe { CreateSolidBrush(color(14, 18, 26)) },
            card: unsafe { CreateSolidBrush(color(24, 31, 43)) },
            cyan: unsafe { CreateSolidBrush(color(60, 190, 220)) },
            green: unsafe { CreateSolidBrush(color(90, 210, 140)) },
            amber: unsafe { CreateSolidBrush(color(230, 175, 70)) },
            dim: unsafe { CreateSolidBrush(color(70, 82, 100)) },
        }
    }

    pub fn destroy(&self) {
        for object in [
            self.small,
            self.normal,
            self.big,
            self.huge,
            self.background,
            self.card,
            self.cyan,
            self.green,
            self.amber,
            self.dim,
        ] {
            unsafe {
                DeleteObject(object);
            }
        }
    }
}

pub fn text(hdc: Handle, x: i32, y: i32, value: &str, font: Handle, rgb: u32) {
    let encoded = wide(value);
    unsafe {
        SelectObject(hdc, font);
        SetTextColor(hdc, rgb);
        SetBkMode(hdc, TRANSPARENT);
        TextOutW(hdc, x, y, encoded.as_ptr(), encoded.len() as i32 - 1);
    }
}

pub fn rectangle(hdc: Handle, x: i32, y: i32, w: i32, h: i32, brush: Handle) {
    let rect = Rect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    };
    unsafe {
        FillRect(hdc, &rect, brush);
    }
}

pub fn polyline(hdc: Handle, points: &[Point], rgb: u32, width: i32) {
    unsafe {
        let pen = CreatePen(PS_SOLID, width, rgb);
        let old = SelectObject(hdc, pen);
        if let Some(first) = points.first() {
            MoveToEx(hdc, first.x, first.y, std::ptr::null_mut());
            for point in &points[1..] {
                LineTo(hdc, point.x, point.y);
            }
        }
        SelectObject(hdc, old);
        DeleteObject(pen);
    }
}

pub struct Window {
    pub hwnd: Handle,
}

impl Window {
    pub fn create(
        class_name: &str,
        title: &str,
        proc: WndProc,
        state: *mut c_void,
    ) -> Result<Self, String> {
        let class_name = wide(class_name);
        let title = wide(title);
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let class = WindowClassExW {
                cb_size: std::mem::size_of::<WindowClassExW>() as u32,
                style: 0,
                window_proc: proc,
                class_extra: 0,
                window_extra: 0,
                instance,
                icon: std::ptr::null_mut(),
                cursor: std::ptr::null_mut(),
                background: std::ptr::null_mut(),
                menu_name: std::ptr::null(),
                class_name: class_name.as_ptr(),
                icon_small: std::ptr::null_mut(),
            };
            if RegisterClassExW(&class) == 0 {
                return Err("RegisterClassExW failed".to_owned());
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                0,
                0,
                320,
                300,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                state,
            );
            if hwnd.is_null() {
                return Err("CreateWindowExW failed".to_owned());
            }
            SetLayeredWindowAttributes(hwnd, 0, 235, LWA_ALPHA);
            Ok(Self { hwnd })
        }
    }

    pub fn run(&self) {
        unsafe {
            let mut msg = Message {
                hwnd: std::ptr::null_mut(),
                message: 0,
                w_param: 0,
                l_param: 0,
                time: 0,
                point: Point { x: 0, y: 0 },
            };
            loop {
                let code = GetMessageW(&mut msg, self.hwnd, 0, 0);
                if code <= 0 {
                    return;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

pub fn work_area(hwnd: Handle) -> Rect {
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            monitor: Rect::default(),
            work: Rect::default(),
            flags: 0,
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return Rect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            };
        }
        info.work
    }
}

pub fn set_position(hwnd: Handle, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

pub fn client_rect(hwnd: Handle) -> Rect {
    let mut rect = Rect::default();
    unsafe {
        GetClientRect(hwnd, &mut rect);
    }
    rect
}

pub fn paint(hwnd: Handle, callback: impl FnOnce(Handle, Rect)) {
    unsafe {
        let mut ps = PaintStruct {
            hdc: std::ptr::null_mut(),
            erase: 0,
            paint: Rect::default(),
            restore: 0,
            inc_update: 0,
            reserved: [0; 32],
        };
        let hdc = BeginPaint(hwnd, &mut ps);
        callback(hdc, client_rect(hwnd));
        EndPaint(hwnd, &ps);
    }
}

pub fn refresh(hwnd: Handle) {
    unsafe {
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

pub fn timer(hwnd: Handle, id: usize, milliseconds: u32) {
    unsafe {
        SetTimer(hwnd, id, milliseconds, None);
    }
}

pub fn stop_timer(hwnd: Handle, id: usize) {
    unsafe {
        KillTimer(hwnd, id);
    }
}

pub fn track_leave(hwnd: Handle) {
    let mut event = TrackMouseEvent {
        cb_size: std::mem::size_of::<TrackMouseEvent>() as u32,
        flags: TME_LEAVE,
        hwnd,
        hover_time: 0,
    };
    unsafe {
        TrackMouseEvent(&mut event);
    }
}

pub fn hotkey(hwnd: Handle, id: i32, key: u8) -> bool {
    unsafe {
        RegisterHotKey(
            hwnd,
            id,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            u32::from(key),
        ) != 0
    }
}

pub fn unregister_hotkeys(hwnd: Handle) {
    unsafe {
        UnregisterHotKey(hwnd, 1);
        UnregisterHotKey(hwnd, 2);
        UnregisterHotKey(hwnd, 3);
    }
}

pub fn store(hwnd: Handle, value: *mut c_void) {
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, value as isize);
    }
}

pub fn load(hwnd: Handle) -> *mut c_void {
    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut c_void }
}

pub fn quit() {
    unsafe {
        PostQuitMessage(0);
    }
}

pub fn default_proc(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    unsafe { DefWindowProcW(hwnd, message, w, l) }
}
