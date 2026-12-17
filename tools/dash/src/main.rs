mod http;
mod json;
mod log_tail;
mod metrics;
mod monitor;
mod render;
mod win;

use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use monitor::{Config, Monitor};
use render::{Edge, View};
use win::{
    Fonts, Handle, WM_CLOSE, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_HOTKEY, WM_LBUTTONDOWN,
    WM_MOUSELEAVE, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONDOWN, WM_TIMER,
};

struct WindowState {
    monitor: Arc<Mutex<Monitor>>,
    fonts: Fonts,
    dock: Edge,
    pinned: bool,
    shown: bool,
    offset: f64,
    hide_at: Option<Instant>,
    tracking: bool,
}

impl WindowState {
    fn new(monitor: Arc<Mutex<Monitor>>) -> Self {
        Self {
            monitor,
            fonts: Fonts::new(),
            dock: Edge::Top,
            pinned: false,
            shown: true,
            offset: 1.0,
            hide_at: None,
            tracking: false,
        }
    }

    fn view(&self) -> View {
        self.monitor
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .view()
    }

    fn geometry(&self, hwnd: Handle) -> (i32, i32, i32, i32) {
        let work = win::work_area(hwnd);
        let (w, h) = if self.dock.vertical() {
            (320, (work.height() - 40).clamp(300, 720))
        } else {
            ((work.width() - 40).clamp(480, 1080), 300)
        };
        let slide = self.offset;
        let (x, y) = match self.dock {
            Edge::Top => (
                work.left + (work.width() - w) / 2,
                work.top - ((h - 3) as f64 * (1.0 - slide)).round() as i32,
            ),
            Edge::Bottom => (
                work.left + (work.width() - w) / 2,
                work.bottom - h + ((h - 3) as f64 * slide).round() as i32,
            ),
            Edge::Left => (
                work.left - ((w - 3) as f64 * (1.0 - slide)).round() as i32,
                work.top + (work.height() - h) / 2,
            ),
            Edge::Right => (
                work.right - w + ((w - 3) as f64 * slide).round() as i32,
                work.top + (work.height() - h) / 2,
            ),
        };
        (x, y, w, h)
    }

    fn place(&self, hwnd: Handle) {
        let (x, y, w, h) = self.geometry(hwnd);
        win::set_position(hwnd, x, y, w, h);
    }

    fn animate(&mut self, hwnd: Handle) {
        if !self.pinned
            && self
                .hide_at
                .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.shown = false;
            self.hide_at = None;
        }
        let target = if self.shown || self.pinned { 1.0 } else { 0.0 };
        if (self.offset - target).abs() > 0.001 {
            self.offset += (target - self.offset) * 0.28;
            if (self.offset - target).abs() <= 0.001 {
                self.offset = target;
            }
            self.place(hwnd);
        }
    }

    fn show(&mut self) {
        self.shown = true;
        self.hide_at = None;
    }

    fn schedule_hide(&mut self) {
        if !self.pinned {
            self.hide_at = Some(Instant::now() + Duration::from_millis(700));
        }
    }

    fn cycle_dock(&mut self, hwnd: Handle) {
        self.dock = self.dock.next();
        self.offset = 1.0;
        self.shown = true;
        self.hide_at = None;
        self.place(hwnd);
    }
}

unsafe extern "system" fn window_proc(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    let pointer = win::load(hwnd);
    if message == WM_CREATE {
        let create = l as *const *mut c_void;
        let pointer = unsafe { *create };
        win::store(hwnd, pointer);
        let state = unsafe { &mut *(pointer as *mut WindowState) };
        state.place(hwnd);
        win::timer(hwnd, 1, 40);
        win::timer(hwnd, 2, 150);
        win::hotkey(hwnd, 1, b'G');
        win::hotkey(hwnd, 2, b'E');
        win::hotkey(hwnd, 3, b'P');
        return 0;
    }
    if pointer.is_null() {
        return win::default_proc(hwnd, message, w, l);
    }
    let state = unsafe { &mut *(pointer as *mut WindowState) };
    match message {
        WM_PAINT => {
            let view = state.view();
            win::paint(hwnd, |hdc, rect| {
                render::draw(hdc, rect, &view, state.dock, state.pinned, &state.fonts);
            });
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            match w {
                1 => state.animate(hwnd),
                2 => win::refresh(hwnd),
                _ => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            state.show();
            if !state.tracking {
                state.tracking = true;
                win::track_leave(hwnd);
            }
            0
        }
        WM_MOUSELEAVE => {
            state.tracking = false;
            state.schedule_hide();
            0
        }
        WM_LBUTTONDOWN => {
            let x = (l & 0xFFFF) as i32;
            let y = ((l >> 16) & 0xFFFF) as i32;
            let rect = win::client_rect(hwnd);
            if (6..=24).contains(&y) && (rect.width() - 46..rect.width() - 28).contains(&x) {
                state.pinned = !state.pinned;
                state.show();
            } else if (6..=24).contains(&y) && (rect.width() - 22..=rect.width() - 4).contains(&x) {
                win::quit();
            }
            0
        }
        WM_RBUTTONDOWN => {
            state.cycle_dock(hwnd);
            0
        }
        WM_HOTKEY => {
            match w {
                1 => {
                    if state.shown && !state.pinned {
                        state.shown = false;
                        state.hide_at = None;
                    } else {
                        state.show();
                    }
                }
                2 => state.cycle_dock(hwnd),
                3 => {
                    state.pinned = !state.pinned;
                    state.show();
                }
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            win::quit();
            0
        }
        WM_DESTROY => {
            win::unregister_hotkeys(hwnd);
            win::stop_timer(hwnd, 1);
            win::stop_timer(hwnd, 2);
            state.fonts.destroy();
            win::quit();
            0
        }
        _ => win::default_proc(hwnd, message, w, l),
    }
}

fn main() {
    let config = match Config::parse(std::env::args().skip(1)) {
        Ok(config) => config,
        Err(error) if error == "help" => {
            print!("{}", monitor::help());
            return;
        }
        Err(error) => {
            eprintln!("gufo-dash: {error}");
            eprintln!("{}", monitor::help());
            std::process::exit(2);
        }
    };

    if config.once {
        let mut monitor = Monitor::new(config);
        monitor.poll();
        print!("{}", render::plain(&monitor.view()));
        return;
    }

    let interval = Duration::from_millis(config.interval_ms);
    let monitor = Arc::new(Mutex::new(Monitor::new(config)));
    let poller = Arc::clone(&monitor);
    thread::spawn(move || {
        loop {
            poller.lock().unwrap_or_else(|e| e.into_inner()).poll();
            thread::sleep(interval);
        }
    });

    let mut state = WindowState::new(monitor);
    match win::Window::create(
        "GufoDashWindow",
        "Gufo Dash",
        window_proc,
        &mut state as *mut _ as *mut c_void,
    ) {
        Ok(window) => window.run(),
        Err(error) => {
            eprintln!("gufo-dash: {error}");
            std::process::exit(1);
        }
    }
}
