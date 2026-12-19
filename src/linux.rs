//! PengVIn native mod, ABI v1. Only the front of `pengvin_host_api_t` is described here, up to `log`; the header allows a mod
//! to rely on a prefix when it checks `size`. Layout from `crates/pengvin-mod/include/pengvin_mod.h` (PengVIn, ABI 1.4).
use std::io::Write;

#[repr(C)]
pub struct Utf8 {
    data: *const u8,
    len: usize,
}

#[repr(C)]
pub struct Host {
    abi_version: u32,
    size: u32,
    title_base: usize,
    title_image_size: u32,
    title_timestamp: u32,
    mod_id: Utf8,
    data_dir: Utf8,
    ctx: usize,
    log: Option<unsafe extern "C" fn(usize, u8, Utf8)>,
}

#[repr(C)]
pub struct Callbacks {
    size: u32,
    user: usize,
    tick: usize,
    overlay: usize,
    on_key: usize,
    on_mouse: usize,
    on_gamepad: usize,
    shutdown: usize,
}

const _: () = assert!(std::mem::size_of::<Utf8>() == 16 && std::mem::size_of::<Callbacks>() == 64 && std::mem::size_of::<Host>() == 72);

unsafe extern "C" fn tick(_: usize, _: u32, _: f64, _: bool) {}
unsafe extern "C" fn overlay(_: usize, _: *const u8) {}
unsafe extern "C" fn on_key(_: usize, _: u8, _: bool, _: u16, _: u8) -> bool {
    false
}
unsafe extern "C" fn on_mouse(_: usize, _: u8, _: i32, _: i32, _: i32) -> bool {
    false
}
unsafe extern "C" fn on_gamepad(_: usize, _: u32, _: bool, _: *mut u8) -> u32 {
    0
}
unsafe extern "C" fn shutdown(_: usize) {}

fn note(dir: &std::path::Path) -> Option<()> {
    std::fs::create_dir_all(dir).ok()?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("probe.txt")).ok()?;
    let exe = std::env::current_exe().ok()?;
    writeln!(f, "loader probe loaded in {} (pid {})", exe.file_name()?.to_string_lossy(), std::process::id()).ok()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pengvin_mod_entry(host: *const Host, callbacks: *mut Callbacks) -> bool {
    let (Some(host), Some(cb)) = (unsafe { host.as_ref() }, unsafe { callbacks.as_mut() }) else { return false };
    if host.abi_version != 1 || (host.size as usize) < std::mem::size_of::<Host>() {
        return false;
    }
    let dir = unsafe { std::slice::from_raw_parts(host.data_dir.data, host.data_dir.len) };
    let _ = note(std::path::Path::new(&*String::from_utf8_lossy(dir)));
    if let Some(log) = host.log {
        let msg = b"loader probe loaded";
        unsafe { log(host.ctx, 2, Utf8 { data: msg.as_ptr(), len: msg.len() }) };
    }
    *cb = Callbacks { size: 64, user: 0, tick: tick as *const () as usize, overlay: overlay as *const () as usize, on_key: on_key as *const () as usize, on_mouse: on_mouse as *const () as usize, on_gamepad: on_gamepad as *const () as usize, shutdown: shutdown as *const () as usize };
    true
}
