//! The game's window (docs/PC_SYSTEM.md, "The window"): an ordinary one, or one that covers the screen it is on.
//!
//! The engine makes one window as it starts and asks Windows for its messages once a frame, on the same thread; its own procedure only hands them
//! on to Windows. So the window is made here, in the way the player wants it, and what comes for it is looked at here first: a wish to close it
//! ends the game, Alt+Enter changes its way, keys and the mouse are the input side's, and the rest is Windows'.
use std::ffi::c_void;
use std::sync::atomic::Ordering::{Acquire, Release};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64};
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Devices::Display::*;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    DEVMODEW, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS, EnumDisplayDevicesW, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MONITORINFOEXW, MonitorFromRect, MonitorFromWindow,
};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_VSC_EX, MapVirtualKeyW, VK_F10};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::imports::Ours;
use super::lock;

/// What the input side does with a message; an answer: it was for it, and nobody else sees it.
pub type Messages = fn(window: *mut c_void, message: u32, wparam: usize, lparam: isize) -> Option<isize>;
static MESSAGES: OnceLock<Messages> = OnceLock::new();

/// The game's window, once there is one.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// It is to cover the screen when it comes.
static BEGINS_WHOLE: AtomicBool = AtomicBool::new(true);
/// It covers its screen; which that is, and where that lay when the window was put over it.
static WHOLE: AtomicBool = AtomicBool::new(false);
static SCREEN: Mutex<(isize, [i32; 4])> = Mutex::new((0, [0; 4]));
/// The size of the pictures it shows: width, height.
static PICTURE: AtomicU64 = AtomicU64::new(0);
/// Where it was as an ordinary window.
static BEFORE: Mutex<Option<RECT>> = Mutex::new(None);

const ORDINARY: u32 = WS_OVERLAPPEDWINDOW;
/// (With the two that let the taskbar and Win+D make it small and bring it back: none of them shows without a title.)
const BARE: u32 = WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX;

pub(super) fn imports() -> Vec<Ours> {
    in_real_pixels();
    const WINDOWS: &str = "ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll";
    vec![
        (WINDOWS, "CreateWindowExA", create as *const () as usize),
        (WINDOWS, "DefWindowProcA", procedure as *const () as usize),
        ("ext-ms-win-rtcore-ntuser-window-l1-1-0.dll", "ShowWindow", show as *const () as usize),
    ]
}

/// All sizes and places are the screen's own pixels from here on. Otherwise Windows tells a screen of 3840x2160 at 200% as one of 1920x1080: pictures
/// of 2560x1440 then were "larger than the screen" ([`larger_than_screen`]), so the desktop put them together with everything else, held them to
/// the screen's refresh and showed them later. Before any window. `LARP_PC_REAL_PIXELS=0`: the way it was.
fn in_real_pixels() {
    if std::env::var("LARP_PC_REAL_PIXELS").is_ok_and(|v| v.trim() == "0") {
        return;
    }
    // SAFETY: a plain call. (It is refused where a manifest or a call before has said it already.)
    let taken = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) } != 0;
    tracing::info!("window: places and sizes are the screen's own pixels: {}", if taken { "yes" } else { "not taken: somebody has said how already" });
}

/// Who gets the messages for keys and the mouse. Before the game runs.
pub(super) fn tell(messages: Messages) {
    let _ = MESSAGES.set(messages);
}

/// What the engine calls once a frame to say that its first thread goes on. When nobody has for half a minute, another thread of its own ends the game.
static GOES_ON: OnceLock<extern "C" fn()> = OnceLock::new();

/// # Safety
/// `base` is where the build all of this is for is mapped.
pub(super) unsafe fn watched(base: usize) {
    const SAYS_SO: usize = 0x221_59F0;
    // SAFETY: a function of the engine's without arguments, by contract.
    let _ = GOES_ON.set(unsafe { std::mem::transmute::<usize, extern "C" fn()>(base + SAYS_SO) });
}

fn ours() -> Option<HWND> {
    let window = WINDOW.load(Acquire);
    (window != 0).then_some(window as HWND)
}

// ---- Where it stands ---------------------------------------------------------------------------------------------------------------------

/// Whether it is to cover the screen or to be an ordinary one: when it comes, or from now on. (The player's setting.)
pub(crate) fn covers(whole: bool) {
    BEGINS_WHOLE.store(whole, Release);
    if let Some(window) = ours() {
        // (Its own thread changes it.)
        // SAFETY: a message for the game's window, without anything that would have to live until it comes.
        unsafe { PostMessageA(window, COVERS, 0, 0) };
    }
}

/// A message of ours: it is to be as [`covers`] says.
const COVERS: u32 = WM_APP + 0x850;

/// Presses a key and lets it go, the way Windows tells the window of it. (For scenes.)
pub(crate) fn press(vk: u8) {
    const GONE_UP: isize = 0b11 << 30;
    let Some(window) = ours() else { return };
    // SAFETY: a plain question, and messages for the game's window.
    unsafe {
        let scan = MapVirtualKeyW(vk.into(), MAPVK_VK_TO_VSC_EX);
        let key = 1 | (scan as isize & 0xff) << 16 | isize::from(scan >> 8 != 0) << 24;
        // (F10 is one of the system's keys, as those are that go down with Alt.)
        let (down, up) = if vk == VK_F10 as u8 { (WM_SYSKEYDOWN, WM_SYSKEYUP) } else { (WM_KEYDOWN, WM_KEYUP) };
        PostMessageA(window, down, vk.into(), key);
        PostMessageA(window, up, vk.into(), key | GONE_UP);
    }
}

fn size(r: &RECT) -> [i32; 2] {
    [r.right - r.left, r.bottom - r.top]
}

/// `[width, height]` made smaller to lie in `room`, its shape kept.
fn within(size: [i32; 2], room: [i32; 2]) -> [i32; 2] {
    let [w, h] = size.map(|n| i64::from(n.max(1)));
    let [across, down] = room.map(|n| i64::from(n.max(1)));
    if w <= across && h <= down {
        return size;
    }
    let made = if w * down > h * across { [across, h * across / w] } else { [w * down / h, down] };
    made.map(|n| n.max(1) as i32)
}

/// Where an ordinary window stands whose inside is as large as the pictures, or as large as `work` (what the taskbar leaves of the screen) has
/// room for: in the middle. `frame`: what its edges and its title take.
fn place(picture: [i32; 2], work: &RECT, frame: [i32; 2]) -> RECT {
    let room = size(work);
    let inside = within(picture, [room[0] - frame[0], room[1] - frame[1]]);
    let [w, h] = [inside[0] + frame[0], inside[1] + frame[1]];
    let (left, top) = (work.left + (room[0] - w) / 2, work.top + (room[1] - h) / 2);
    RECT { left, top, right: left + w, bottom: top + h }
}

/// A screen: all of it, and what the taskbar leaves of it.
fn screen(of: HWND, otherwise: u32) -> (HMONITOR, RECT, RECT) {
    // SAFETY: plain questions; the answer goes into a structure that says its size.
    unsafe {
        let monitor = MonitorFromWindow(of, otherwise);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(monitor, &mut info);
        (monitor, info.rcMonitor, info.rcWork)
    }
}

/// All of a screen and what the taskbar leaves of it, and the name it has among the devices (`\\.\DISPLAY1`).
fn told(monitor: HMONITOR) -> Option<(RECT, RECT, Vec<u16>)> {
    // SAFETY: a plain question; the answer goes into a structure that says its size.
    unsafe {
        let mut info: MONITORINFOEXW = std::mem::zeroed();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        (GetMonitorInfoW(monitor, (&raw mut info).cast()) != 0).then(|| (info.monitorInfo.rcMonitor, info.monitorInfo.rcWork, info.szDevice.to_vec()))
    }
}

/// How many pictures a second the screen the game's window is on shows; none: there is no window, or nobody says. (Asked again when the window is on
/// another screen or that one has another rate: the exact answer takes Windows some time.)
pub(crate) fn refresh() -> Option<f64> {
    static LAST: Mutex<(isize, u32, Option<f64>)> = Mutex::new((0, 0, None));
    let window = ours()?;
    // SAFETY: a plain question.
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    let (.., device) = told(monitor)?;
    // SAFETY: a name that ends with nought, and a structure that says its size.
    let whole = unsafe {
        let mut mode: DEVMODEW = std::mem::zeroed();
        mode.dmSize = size_of::<DEVMODEW>() as u16;
        (EnumDisplaySettingsW(device.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode) != 0).then_some(mode.dmDisplayFrequency)?
    };
    let mut last = lock(&LAST);
    if (last.0, last.1) != (monitor as isize, whole) {
        // (Nought and one are "the hardware's own".)
        *last = (monitor as isize, whole, exactly(&device).or((whole > 1).then_some(f64::from(whole))));
        tracing::info!("window: its screen shows {:?} pictures a second", last.2);
    }
    last.2
}

/// The rate of the screen on this device as it is, 59.94 say, where the usual question rounds.
fn exactly(device: &[u16]) -> Option<f64> {
    // SAFETY: Windows fills as many of each as it is given room for, and says how many; each request says its kind and size.
    unsafe {
        let (mut paths, mut modes) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) != 0 {
            return None;
        }
        let mut all: Vec<DISPLAYCONFIG_PATH_INFO> = vec![std::mem::zeroed(); paths as usize];
        let mut its: Vec<DISPLAYCONFIG_MODE_INFO> = vec![std::mem::zeroed(); modes as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut paths, all.as_mut_ptr(), &mut modes, its.as_mut_ptr(), std::ptr::null_mut()) != 0 {
            return None;
        }
        all.iter().take(paths as usize).find_map(|path| {
            let mut name: DISPLAYCONFIG_SOURCE_DEVICE_NAME = std::mem::zeroed();
            name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            name.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            (name.header.adapterId, name.header.id) = (path.sourceInfo.adapterId, path.sourceInfo.id);
            let rate = path.targetInfo.refreshRate;
            (DisplayConfigGetDeviceInfo(&mut name.header) == 0 && text(&name.viewGdiDeviceName) == text(device) && rate.Numerator != 0 && rate.Denominator != 0)
                .then(|| f64::from(rate.Numerator) / f64::from(rate.Denominator))
        })
    }
}

/// What the maker's name of the screen on this device is (`\\?\DISPLAY#...`): it stays the same when screens are put in another order.
fn maker(device: &[u16]) -> String {
    const ITS_PATH: u32 = 1;
    // SAFETY: a name that ends with nought, and a structure that says its size.
    unsafe {
        let mut found: DISPLAY_DEVICEW = std::mem::zeroed();
        found.cb = size_of::<DISPLAY_DEVICEW>() as u32;
        if EnumDisplayDevicesW(device.as_ptr(), 0, &mut found, ITS_PATH) == 0 {
            return String::new();
        }
        text(&found.DeviceID)
    }
}

fn text(wide: &[u16]) -> String {
    String::from_utf16_lossy(wide.split(|&c| c == 0).next().unwrap_or_default())
}

/// The screen `LARP_DISPLAY` names, by either of its names, if it is there: all of it, and what the taskbar leaves.
fn asked_for() -> Option<(RECT, RECT)> {
    let wanted = std::env::var("LARP_DISPLAY").ok()?;
    let wanted = wanted.trim();
    if wanted.is_empty() || wanted.eq_ignore_ascii_case("primary") {
        return None;
    }
    unsafe extern "system" fn one(monitor: HMONITOR, _: HDC, _: *mut RECT, all: LPARAM) -> i32 {
        // SAFETY: the list below, which outlives the question.
        unsafe { (*(all as *mut Vec<HMONITOR>)).push(monitor) };
        1
    }
    let mut all: Vec<HMONITOR> = Vec::new();
    // SAFETY: `one` is called before this returns, with the list.
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(one), &raw mut all as LPARAM) };
    let found = all.into_iter().filter_map(told).find(|(_, _, device)| text(device).eq_ignore_ascii_case(wanted) || maker(device).eq_ignore_ascii_case(wanted));
    if found.is_none() {
        tracing::warn!("window: no screen is called {wanted} (LARP_DISPLAY): the first one it is");
    }
    found.map(|(whole, work, _)| (whole, work))
}

fn picture() -> [i32; 2] {
    let packed = PICTURE.load(Acquire);
    [(packed >> 32) as i32, packed as u32 as i32]
}

fn ordinary_place(of: HWND) -> RECT {
    ordinary_place_in(&screen(of, MONITOR_DEFAULTTOPRIMARY).2)
}

fn ordinary_place_in(work: &RECT) -> RECT {
    let mut frame = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: a plain question.
    unsafe { AdjustWindowRectEx(&mut frame, ORDINARY, 0, 0) };
    place(picture(), work, size(&frame))
}

fn move_to(window: HWND, r: &RECT, more: SET_WINDOW_POS_FLAGS) {
    let [w, h] = size(r);
    // SAFETY: the game's window, on its thread or asked of it.
    unsafe { SetWindowPos(window, std::ptr::null_mut(), r.left, r.top, w, h, SWP_NOZORDER | SWP_NOOWNERZORDER | more) };
}

/// The screen it is on, and where that lies.
fn its_screen(window: HWND) -> (isize, [i32; 4]) {
    let (monitor, r, _) = screen(window, MONITOR_DEFAULTTONEAREST);
    (monitor as isize, [r.left, r.top, r.right, r.bottom])
}

/// Lets it cover the screen it is on.
fn cover(window: HWND, more: SET_WINDOW_POS_FLAGS) {
    let on = its_screen(window);
    // (Before it moves: that brings messages which ask for it.)
    *lock(&SCREEN) = on;
    let [left, top, right, bottom] = on.1;
    move_to(window, &RECT { left, top, right, bottom }, more);
}

/// (Nothing can be done about where it stands then: Windows brings it back as it was.)
fn is_small(window: HWND) -> bool {
    // SAFETY: a plain question.
    unsafe { IsIconic(window) != 0 }
}

/// Whether some of a place is on a screen there is.
fn on_a_screen(r: &RECT) -> bool {
    // SAFETY: a plain question.
    unsafe { !MonitorFromRect(r, MONITOR_DEFAULTTONULL).is_null() }
}

/// From the one way to the other. On the window's thread.
fn change(window: HWND, whole: bool) {
    let style = |style: u32| {
        // SAFETY: the game's window, on its own thread.
        unsafe { SetWindowLongPtrA(window, GWL_STYLE, (style | WS_VISIBLE) as isize) };
    };
    WHOLE.store(whole, Release);
    if whole {
        let mut now = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: as above.
        let known = unsafe { IsZoomed(window) == 0 && IsIconic(window) == 0 && GetWindowRect(window, &mut now) != 0 };
        *lock(&BEFORE) = known.then_some(now);
        style(BARE);
        cover(window, SWP_FRAMECHANGED);
    } else {
        // (The screen it was on may have gone since.)
        let before = lock(&BEFORE).take().filter(on_a_screen);
        style(ORDINARY);
        move_to(window, &before.unwrap_or_else(|| ordinary_place(window)), SWP_FRAMECHANGED);
    }
    tracing::info!("window: {}", if whole { "it covers its screen" } else { "an ordinary one" });
}

// ---- What the engine calls ---------------------------------------------------------------------------------------------------------------

/// The engine asks for a window as large as its pictures.
extern "system" fn create(
    more: u32,
    class: *const u8,
    name: *const u8,
    _style: u32,
    _x: i32,
    _y: i32,
    width: i32,
    height: i32,
    _parent: HWND,
    _menu: HMENU,
    instance: *mut c_void,
    _own: *const c_void,
) -> HWND {
    PICTURE.store(u64::from(width as u32) << 32 | u64::from(height as u32), Release);
    let whole = BEGINS_WHOLE.load(Acquire);
    let (all, work) = asked_for().unwrap_or_else(|| {
        let (_, all, work) = screen(std::ptr::null_mut(), MONITOR_DEFAULTTOPRIMARY);
        (all, work)
    });
    let at = if whole { all } else { ordinary_place_in(&work) };
    let [w, h] = size(&at);
    let style = if whole { BARE } else { ORDINARY };
    let none = std::ptr::null_mut();
    // SAFETY: the engine's class and name; a window of the thread that asks for it.
    let window = unsafe { CreateWindowExA(more, class, name, style, at.left, at.top, w, h, none, none, instance, std::ptr::null()) };
    if !window.is_null() {
        WHOLE.store(whole, Release);
        *lock(&SCREEN) = its_screen(window);
        WINDOW.store(window as isize, Release);
        // SAFETY: a plain question.
        wears(window, unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()) });
        tracing::info!("window: {w}x{h} at {},{} for pictures of {width}x{height}; {}", at.left, at.top, if whole { "it covers its screen" } else { "an ordinary one" });
    }
    window
}

/// Gives the window the icon of the program at `module` (`apps/larp`, `build_support/exe_icon.rs`), for the taskbar and Alt+Tab: the engine's class has
/// none. Without one in the program it stays as it is.
fn wears(window: HWND, module: *mut c_void) {
    for (which, across, down) in [(ICON_BIG, SM_CXICON, SM_CYICON), (ICON_SMALL, SM_CXSMICON, SM_CYSMICON)] {
        // SAFETY: a resource by its number, in a program that stays; Windows keeps a shared one for good.
        unsafe {
            let icon = LoadImageW(module, std::ptr::without_provenance(1), IMAGE_ICON, GetSystemMetrics(across), GetSystemMetrics(down), LR_SHARED);
            if !icon.is_null() {
                SendMessageW(window, WM_SETICON, which as usize, icon as isize);
            }
        }
    }
}

/// Above all other windows, once, without the keys. Windows refuses [`SetForegroundWindow`] to a program that was not started by hand just now, or while
/// somebody types elsewhere: the game then began behind everything else and was not to be seen.
fn on_top(window: HWND) {
    for place in [HWND_TOPMOST, HWND_NOTOPMOST] {
        // SAFETY: the game's window.
        unsafe { SetWindowPos(window, place, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
    }
}

/// (It is shown, and comes to the front, however the engine wishes to show it.)
extern "system" fn show(window: HWND, _how: i32) -> i32 {
    // SAFETY: the engine's window.
    unsafe {
        let was = ShowWindow(window, SW_SHOW);
        on_top(window);
        SetForegroundWindow(window);
        crate::panels::waiting::over();
        was
    }
}

/// All messages for windows of the engine's.
extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let answer = if ours() == Some(window) { looked_at(window, message, wparam, lparam) } else { None };
    // SAFETY: as Windows gave them.
    answer.unwrap_or_else(|| unsafe { DefWindowProcA(window, message, wparam, lparam) })
}

/// What a message asks for that Windows would not do, or not so.
#[derive(Debug, PartialEq)]
enum Wish {
    End,
    /// Alt+Enter, and what else comes of that key while it is down.
    Change,
    /// It would do harm: Alt or F10 alone, or a click on the title's right or left end, opens a menu and holds the thread until something closes it. The
    /// engine takes a thread that is held for half a minute for a dead one ([`GOES_ON`]).
    Nothing,
}

/// In what comes with a key: it was down already.
const STILL_DOWN: isize = 1 << 30;
/// The name of a timer.
const HELD: usize = 0x850;

fn wish(message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<Wish> {
    const ALT: isize = 1 << 29;
    const ENTER: usize = 13;
    const SC_SCREENSAVE: u32 = 0xF140;
    /// (Windows' own name for what a click on the taskbar asks for.)
    const WM_POPUPSYSTEMMENU: u32 = 0x0313;
    match message {
        WM_CLOSE | WM_DESTROY => Some(Wish::End),
        WM_SYSCOMMAND => match (wparam & 0xFFF0) as u32 {
            SC_CLOSE => Some(Wish::End),
            SC_KEYMENU | SC_MOUSEMENU | SC_SCREENSAVE | SC_MONITORPOWER => Some(Wish::Nothing),
            _ => None,
        },
        // (Two clicks on the icon close a window; one opens that menu.)
        WM_NCLBUTTONDOWN if wparam as u32 == HTSYSMENU => Some(Wish::Nothing),
        WM_NCRBUTTONDOWN | WM_NCRBUTTONUP | WM_POPUPSYSTEMMENU => Some(Wish::Nothing),
        WM_SYSKEYDOWN if wparam == ENTER && lparam & (ALT | STILL_DOWN) == ALT => Some(Wish::Change),
        WM_SYSKEYDOWN | WM_SYSCHAR if wparam == ENTER && lparam & ALT != 0 => Some(Wish::Nothing),
        _ => None,
    }
}

fn looked_at(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    match wish(message, wparam, lparam) {
        Some(Wish::End) => {
            super::ending::end("the window was closed");
            return Some(0);
        }
        Some(Wish::Change) => {
            change(window, !WHOLE.load(Acquire));
            return Some(0);
        }
        Some(Wish::Nothing) => return Some(0),
        None => {}
    }
    if message == COVERS {
        let whole = BEGINS_WHOLE.load(Acquire);
        if whole != WHOLE.load(Acquire) {
            change(window, whole);
        }
        return Some(0);
    }
    if let Some(answer) = MESSAGES.get().and_then(|messages| messages(window, message, wparam, lparam)) {
        return Some(answer);
    }
    let whole = WHOLE.load(Acquire);
    match message {
        // (All of it is painted anew with every frame.)
        WM_ERASEBKGND => return Some(1),
        WM_DISPLAYCHANGE | WM_DPICHANGED if whole && !is_small(window) => cover(window, SWP_NOACTIVATE),
        // SAFETY: Windows sends the place it proposes along.
        WM_DPICHANGED if !whole && lparam != 0 => move_to(window, unsafe { &*(lparam as *const RECT) }, SWP_NOACTIVATE),
        // Somebody moved it to another screen; or it comes back, and its screen is as large as that no longer.
        WM_WINDOWPOSCHANGED if whole && !is_small(window) => {
            let before = *lock(&SCREEN);
            if its_screen(window) != before {
                cover(window, SWP_NOACTIVATE);
            }
        }
        // Windows holds this thread for as long as somebody moves an ordinary window or pulls at its edge. Meanwhile it says that it goes on.
        // SAFETY: plain calls for the game's window, on its own thread.
        WM_ENTERSIZEMOVE => _ = unsafe { SetTimer(window, HELD, 1000, None) },
        // SAFETY: as above.
        WM_EXITSIZEMOVE => _ = unsafe { KillTimer(window, HELD) },
        WM_TIMER if wparam == HELD => {
            GOES_ON.get().inspect(|says| says());
            return Some(0);
        }
        _ => {}
    }
    None
}

// ---- What the renderer asks --------------------------------------------------------------------------------------------------------------

/// The game's window, if there is one yet.
pub(crate) fn handle() -> Option<usize> {
    ours().map(|window| window as usize)
}

pub(crate) fn lives(window: usize) -> bool {
    // SAFETY: Windows takes any number for a window.
    unsafe { IsWindow(window as HWND) != 0 }
}

/// It shows pictures of this size from here on.
pub(crate) fn shows([width, height]: [u32; 2]) {
    PICTURE.store(u64::from(width) << 32 | u64::from(height), Release);
}

/// Whether pictures of this size are larger than its screen. (Windows then has to make them smaller itself.)
pub(crate) fn larger_than_screen([width, height]: [u32; 2]) -> bool {
    let Some(window) = ours() else { return false };
    let [w, h] = size(&screen(window, MONITOR_DEFAULTTONEAREST).1).map(|n| n.max(0) as u32);
    w > 0 && h > 0 && (width > w || height > h)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    #[test]
    fn an_ordinary_window_has_room_for_the_picture_or_for_as_much_as_there_is() {
        assert_eq!(within([1280, 720], [2560, 1440]), [1280, 720]);
        assert_eq!(within([3840, 2160], [2560, 1400]), [2488, 1400]);
        assert_eq!(within([3840, 2160], [1000, 1400]), [1000, 562]);
        assert_eq!(within([0, 0], [100, 100]), [0, 0]);
        let at = |r: RECT| [r.left, r.top, r.right, r.bottom];
        // In the middle of what the taskbar leaves; the frame comes on top of the picture.
        assert_eq!(at(place([1280, 720], &rect(0, 0, 2560, 1400), [16, 40])), [632, 320, 1928, 1080]);
        // As large as the screen: smaller, with its shape kept.
        assert_eq!(at(place([2560, 1440], &rect(100, 0, 2660, 1400), [16, 40])), [163, 0, 2596, 1400]);
    }

    #[test]
    fn a_place_no_screen_shows_is_none_to_go_back_to() {
        let all = screen(std::ptr::null_mut(), MONITOR_DEFAULTTOPRIMARY).1;
        assert!(on_a_screen(&rect(all.left + 10, all.top + 10, all.left + 700, all.top + 500)));
        assert!(!on_a_screen(&rect(-30_000, -30_000, -29_000, -29_500)));
    }

    #[test]
    fn a_window_wears_the_icon_of_its_program() {
        // SAFETY: a small window of our own that nobody sees, on this thread, gone at the end; a library of Windows' read for its pictures alone.
        unsafe {
            use windows_sys::Win32::System::LibraryLoader::{LOAD_LIBRARY_AS_DATAFILE, LoadLibraryExW};
            let file: Vec<u16> = "shell32.dll\0".encode_utf16().collect();
            let pictures = LoadLibraryExW(file.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
            let window = CreateWindowExA(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, c"STATIC".as_ptr().cast(), c"".as_ptr().cast(), BARE, 0, 0, 8, 8, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
            assert!(!window.is_null() && !pictures.is_null());
            let has = |which: u32| SendMessageW(window, WM_GETICON, which as usize, 0);
            assert_eq!([has(ICON_BIG), has(ICON_SMALL)], [0; 2]);
            wears(window, pictures);
            assert!(has(ICON_BIG) != 0 && has(ICON_SMALL) != 0);
            DestroyWindow(window);
        }
    }

    #[test]
    fn a_bare_window_comes_up_on_top_and_back_from_the_taskbar() {
        // SAFETY: a small window of our own, on this thread, gone at the end.
        unsafe {
            let make = |x| CreateWindowExA(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, c"STATIC".as_ptr().cast(), c"".as_ptr().cast(), BARE, x, 0, 8, 8, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
            let (game, other) = (make(0), make(0));
            assert!(!game.is_null() && !other.is_null());
            let above = |a: HWND, b: HWND| {
                let mut at = GetWindow(b, GW_HWNDPREV);
                while !at.is_null() && at != a {
                    at = GetWindow(at, GW_HWNDPREV);
                }
                at == a
            };
            ShowWindow(game, SW_SHOWNA);
            ShowWindow(other, SW_SHOWNA);
            on_top(other);
            assert!(above(other, game));
            on_top(game);
            assert!(above(game, other));
            // (Not in front of everything for good.)
            assert_eq!(GetWindowLongPtrA(game, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST, 0);
            // What the taskbar asks for.
            DefWindowProcA(game, WM_SYSCOMMAND, SC_MINIMIZE as usize, 0);
            assert_ne!(IsIconic(game), 0);
            DefWindowProcA(game, WM_SYSCOMMAND, SC_RESTORE as usize, 0);
            assert_eq!(IsIconic(game), 0);
            DestroyWindow(game);
            DestroyWindow(other);
        }
    }

    #[test]
    fn a_screen_is_found_by_its_names() {
        let (monitor, all, _) = screen(std::ptr::null_mut(), MONITOR_DEFAULTTOPRIMARY);
        let (whole, _, device) = told(monitor).unwrap();
        assert_eq!(size(&whole), size(&all));
        assert!(text(&device).starts_with(r"\\.\"), "{}", text(&device));
        assert!(maker(&device).is_empty() || maker(&device).starts_with(r"\\?\"), "{}", maker(&device));
    }

    #[test]
    fn messages_are_told_apart() {
        const ALT: isize = 1 << 29;
        let of = |message, wparam: u32, lparam| wish(message, wparam as usize, lparam);
        assert_eq!(of(WM_CLOSE, 0, 0), Some(Wish::End));
        // (Windows uses the lowest four bits itself.)
        assert_eq!(of(WM_SYSCOMMAND, SC_CLOSE | 3, 0), Some(Wish::End));
        assert_eq!(of(WM_SYSCOMMAND, SC_KEYMENU, 0), Some(Wish::Nothing));
        assert_eq!(of(WM_SYSCOMMAND, SC_MINIMIZE, 0), None);
        // What holds the thread until a key or a click ends it.
        assert_eq!(of(WM_SYSCOMMAND, SC_MOUSEMENU | 3, 0), Some(Wish::Nothing));
        assert_eq!((of(WM_NCRBUTTONUP, HTCAPTION, 0), of(WM_NCLBUTTONDOWN, HTSYSMENU, 0)), (Some(Wish::Nothing), Some(Wish::Nothing)));
        assert_eq!((of(WM_NCLBUTTONDOWN, HTCAPTION, 0), of(WM_NCLBUTTONDOWN, HTCLOSE, 0)), (None, None));
        assert_eq!(of(WM_SYSKEYDOWN, 13, ALT), Some(Wish::Change));
        assert_eq!(of(WM_SYSKEYDOWN, 13, ALT | 1 << 30), Some(Wish::Nothing));
        assert_eq!(of(WM_SYSCHAR, 13, ALT), Some(Wish::Nothing));
        assert_eq!(of(WM_SYSKEYDOWN, 13, 0), None);
        assert_eq!(of(WM_KEYDOWN, 13, ALT), None);
    }
}
