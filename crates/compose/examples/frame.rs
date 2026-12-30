//! The frame around the screen with one panel that flows out of its upper edge: what it looks like, and what it costs.
//!
//!     cargo run --release -p smooth-compose --example frame -- [--auto | --hold | --rest] [--bare] [--seconds N]
//!
//! Touch the middle of the upper edge to open the panel. `--auto` opens and closes it by itself, `--hold` keeps it open,
//! `--rest` keeps it closed; with these the mouse is left alone.
//! `--bare` has the window but nothing in it, to compare with. Nothing else on the computer is changed.
use smooth_compose::*;
use smooth_motion::Motion;
use smooth_shapes::{color::rgb, rect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::*;

const CLASS: PCWSTR = w!("ZerolestiaFrameTrial");
const PANEL_W: f32 = 680.0;
const PANEL_H: f32 = 300.0;

struct Scene {
    fluid: Fluid,
    depth: CompositionPropertySet,
    known: RefCell<smooth_motion::Animated>,
    gfx: Rc<Gfx>,
    scale: f32,
    size: (i32, i32),
    show: HWND,
    input: HWND,
    open: Cell<bool>,
    frames: Cell<usize>,
}
thread_local! { static SCENE: RefCell<Option<Rc<Scene>>> = const { RefCell::new(None) }; }

impl Scene {
    fn turn(&self, open: bool) -> Result<()> {
        if self.open.replace(open) == open {
            return Ok(());
        }
        let m = Motion::default();
        let (to, spring) = (if open { PANEL_H * self.scale } else { 0.0 }, if open { m.panel() } else { m.retreat() });
        let (until, frames) = self.fluid.go(0, to, spring)?;
        self.frames.set(frames);
        self.wait(until);
        glass::drive(&self.gfx.compositor, &self.depth, h!("d"), &mut self.known.borrow_mut(), to, spring, Instant::now())?;
        self.reach();
        Ok(())
    }
    /// Be called again when the movement is over.
    fn wait(&self, until: Option<Instant>) {
        if let Some(t) = until {
            unsafe { SetTimer(Some(self.show), 3, t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1, None) };
        }
    }
    /// Where the mouse counts: a thread along the edge, or the panel.
    fn reach(&self) {
        if self.input.is_invalid() {
            return;
        }
        let w = (PANEL_W * self.scale) as i32;
        let h = if self.open.get() { ((PANEL_H + 24.0) * self.scale) as i32 } else { 3 };
        unsafe {
            let _ = SetWindowPos(self.input, Some(HWND_TOPMOST), (self.size.0 - w) / 2, 0, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let scene = SCENE.with(|s| s.try_borrow().ok().and_then(|s| s.clone()));
    if let Some(s) = scene {
        match m {
            WM_MOUSEMOVE => {
                let _ = s.turn(true);
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                let _ = unsafe { TrackMouseEvent(&mut t) };
            }
            0x02A3 /* WM_MOUSELEAVE */ => _ = s.turn(false),
            WM_TIMER if w.0 == 1 => _ = s.turn(!s.open.get()),
            WM_TIMER if w.0 == 3 => {
                let _ = unsafe { KillTimer(Some(h), 3) };
                s.wait(s.fluid.tick(Instant::now()).ok().flatten());
            }
            WM_TIMER => unsafe { PostQuitMessage(0) },
            _ => {}
        }
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// Something like a dashboard, so that the panel has its real weight.
fn dashboard(p: &mut Painter) {
    let (ink, dim, card, accent) = (rgb(0xe6e1ec), rgb(0xa9a2b6), rgb(0x2a2634), rgb(0xc9b6ff));
    let t = |size, weight, color, align| TextStyle { size, weight, align, color, wrap: false };
    let all = rect(20.0, 14.0, PANEL_W - 40.0, PANEL_H - 34.0);
    let cards = [rect(all.x, all.y, 150.0, all.h), rect(all.x + 162.0, all.y, 260.0, all.h), rect(all.x + 434.0, all.y, all.w - 434.0, all.h)];
    for c in cards {
        p.fill(c, 18.0, card);
    }
    let c = cards[0];
    p.text("16", rect(c.x, c.y + 36.0, c.w, 60.0), t(52.0, 700, accent, Align::Center));
    p.text("59", rect(c.x, c.y + 98.0, c.w, 60.0), t(52.0, 700, ink, Align::Center));
    p.text("Mié 30 dic", rect(c.x, c.y + 178.0, c.w, 22.0), t(14.0, 500, dim, Align::Center));
    let c = cards[1];
    for i in 0..35 {
        let (x, y) = (c.x + 14.0 + (i % 7) as f32 * 33.5, c.y + 40.0 + (i / 7) as f32 * 42.0);
        if i == 30 {
            p.circle(x + 15.0, y + 15.0, 15.0, accent);
        }
        p.text(&format!("{}", i % 31 + 1), rect(x, y, 30.0, 30.0), t(13.0, 500, if i == 30 { rgb(0x2b2140) } else { ink }, Align::Center));
    }
    p.text("Diciembre", rect(c.x + 18.0, c.y + 10.0, 200.0, 24.0), t(14.0, 600, dim, Align::Left));
    let c = cards[2];
    for (i, (name, v)) in [("CPU", 0.12), ("RAM", 0.46), ("Disco", 0.71)].into_iter().enumerate() {
        let y = c.y + 48.0 + i as f32 * 78.0;
        p.ring(c.x + 42.0, y, 24.0, 5.0, v, accent, rgb(0x40394f));
        p.text(name, rect(c.x + 80.0, y - 20.0, 120.0, 20.0), t(14.0, 600, ink, Align::Left));
        p.text(&format!("{:.0} %", v * 100.0), rect(c.x + 80.0, y + 1.0, 120.0, 18.0), t(13.0, 400, dim, Align::Left));
    }
}

fn usage() -> (f64, f64, f64) {
    unsafe {
        let me = GetCurrentProcess();
        let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
        let _ = GetProcessMemoryInfo(me, &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size_of_val(&m) as u32);
        let (mut a, mut b, mut k, mut u) = Default::default();
        let _ = GetProcessTimes(me, &mut a, &mut b, &mut k, &mut u);
        let t = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e4;
        (m.PrivateUsage as f64 / 1048576.0, m.WorkingSetSize as f64 / 1048576.0, t(k) + t(u))
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |n: &str| args.iter().any(|a| a == n);
    let seconds = args.iter().position(|a| a == "--seconds").and_then(|i| args.get(i + 1)?.parse::<u32>().ok());
    let bare = has("--bare");
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let hi: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let scale = GetDpiForSystem() as f32 / 96.0;
        let common = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let show = CreateWindowExW(common | WS_EX_TRANSPARENT | WS_EX_LAYERED, CLASS, w!(""), WS_POPUP, 0, 0, w, h, None, None, Some(hi), None)?;
        SetLayeredWindowAttributes(show, COLORREF(0), 255, LWA_ALPHA)?;
        let on = BOOL(1);
        let _ = SetPropW(show, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
        let _ = DwmSetWindowAttribute(show, DWMWA_USE_HOSTBACKDROPBRUSH, &on as *const _ as _, 4);
        let _ = DwmSetWindowAttribute(show, DWMWA_EXCLUDED_FROM_PEEK, &on as *const _ as _, 4);

        let gfx = Gfx::new()?;
        let c = &gfx.compositor;
        let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(show, false)?;
        let root = c.CreateContainerVisual()?;
        target.SetRoot(&root)?;

        let px = |v: f32| (v * scale).round();
        let border = Border { size: (w as f32, h as f32), thick: [px(8.0), px(8.0), px(8.0), px(8.0)], radius: px(22.0) };
        let from = (w as f32 - px(PANEL_W)) / 2.0;
        let bulge = Bulge { side: Side::Top, from, to: from + px(PANEL_W), depth: px(PANEL_H), radius: px(26.0), fillet: px(24.0), speed: 0.0 };
        let skin = Skin { fill: rgb(0x17141f), rim: rgb(0xffffff).alpha(0.09), shadow: 1.0, reach: px(9.0) };
        let fluid = Fluid::new(&gfx, border, &skin, &[bulge])?;
        if !bare {
            root.Children()?.InsertAtTop(&fluid.root)?;
        }
        let depth = c.CreatePropertySet()?;
        depth.InsertScalar(h!("d"), 0.0)?;
        let content = gfx.layer()?;
        if !bare {
            content.paint(PANEL_W, PANEL_H, scale, dashboard)?;
            let x = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3({from}, {} + g.d, 0)", border.thick[0] - px(PANEL_H))))?;
            x.SetReferenceParameter(h!("g"), &depth)?;
            content.visual.StartAnimation(h!("Offset"), &x)?;
            root.Children()?.InsertAtTop(&content.visual)?;
        }
        let by_hand = !(has("--auto") || has("--hold") || has("--rest"));
        let input = if by_hand { CreateWindowExW(common, CLASS, w!("Zerolestia frame"), WS_POPUP, 0, 0, 1, 1, None, None, Some(hi), None)? } else { HWND::default() };
        let scene = Rc::new(Scene { fluid, depth, known: RefCell::new(smooth_motion::Animated::new(0.0)), gfx: gfx.clone(), scale, size: (w, h), show, input, open: Cell::new(false), frames: Cell::new(0) });
        scene.reach();
        SCENE.with(|s| *s.borrow_mut() = Some(scene.clone()));
        let _ = ShowWindow(show, SW_SHOWNOACTIVATE);
        gfx.trim();
        if has("--hold") {
            scene.turn(true)?;
        }
        if has("--auto") {
            SetTimer(Some(show), 1, 900, None);
        }
        if let Some(s) = seconds {
            SetTimer(Some(show), 2, s * 1000, None);
        }
        let (since, before) = (Instant::now(), usage().2);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let (private, set, cpu) = usage();
        let took = since.elapsed().max(Duration::from_millis(1)).as_secs_f64() * 1000.0;
        println!("{}: {private:.1} MB private, {set:.1} MB working set, {:.0} ms CPU in {:.1} s = {:.3} % of the computer, {} key frames", args.join(" "), cpu - before, took / 1000.0, (cpu - before) / took * 100.0 / std::thread::available_parallelism().map_or(1, |n| n.get()) as f64, scene.frames.get());
        SCENE.with(|s| s.borrow_mut().take());
    }
    Ok(())
}
