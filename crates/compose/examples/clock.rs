//! How long the animations of the compositor really take, and what `pace` makes of it.
//!
//!     cargo run --release -p smooth-compose --example clock
use smooth_compose::*;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::*;

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}
fn main() -> Result<()> {
    unsafe {
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let hi: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, lpszClassName: w!("ZlClock"), ..Default::default() });
        let show = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT, w!("ZlClock"), w!(""), WS_POPUP, 0, 0, 24, 2, None, None, Some(hi), None)?;
        let gfx = Gfx::new()?;
        let c = &gfx.compositor;
        let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(show, false)?;
        let root = c.CreateContainerVisual()?;
        target.SetRoot(&root)?;
        let _ = ShowWindow(show, SW_SHOWNOACTIVATE);
        SetTimer(None, 0, 9500, None);
        pace::measure(c)?;
        let begin = Instant::now();
        for (i, (delay, long)) in [(0u64, 500u64), (0, 1000), (0, 2000), (0, 4000), (0, 8000), (3000, 1000), (6000, 1000)].into_iter().enumerate() {
            let v = c.CreateSpriteVisual()?;
            v.SetSize(windows_numerics::Vector2 { X: 2.0, Y: 2.0 })?;
            v.SetBrush(&c.CreateColorBrushWithColor(windows::UI::Color { A: 255, R: 40, G: 40, B: 40 })?)?;
            root.Children()?.InsertAtTop(&v)?;
            let b = c.CreateScopedBatch(CompositionBatchTypes::Animation)?;
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, i as f32 * 3.0)?;
            a.InsertKeyFrame(1.0, i as f32 * 3.0 + 1.0)?;
            a.SetDuration(glass::span(Duration::from_millis(long)))?;
            a.SetDelayTime(glass::span(Duration::from_millis(delay)))?;
            v.StartAnimation(h!("Offset.X"), &a)?;
            b.End()?;
            b.Completed(&TypedEventHandler::new(move |_, _| {
                let t = begin.elapsed().as_secs_f64() * 1000.0;
                println!("wait {delay} + last {long}: {t:.0} ms, {:.1} % faster; known: {:.4}", ((delay + long) as f64 / t - 1.0) * 100.0, pace::pace());
                Ok(())
            }))?;
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() && m.message != WM_TIMER {
            DispatchMessageW(&m);
        }
    }
    Ok(())
}
