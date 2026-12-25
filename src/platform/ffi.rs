use std::{
    ffi::{CStr, c_char, c_void},
    os::fd::{AsRawFd, BorrowedFd},
};
type Pairs = Vec<(String, String)>;
type Emit = unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char);
unsafe extern "C" {
    fn qf_identity(ctx: *mut c_void, emit: Emit, cpu_only: i32, privacy: i32);
    fn qf_network(ctx: *mut c_void, emit: Emit) -> i32;
    fn qf_metric(index: i32) -> i64;
    fn qf_disk(path: *const c_char, values: *mut u64) -> i32;
    fn qf_threads(fd: i32) -> i64;
}
unsafe extern "C" fn append(ctx: *mut c_void, key: *const c_char, value: *const c_char) {
    // SAFETY: our synchronous adapter passes two live NUL-terminated strings
    // and the unique vector pointer provided by pairs(). No pointers escape.
    unsafe {
        let copy = |s| CStr::from_ptr(s).to_string_lossy().into_owned();
        (*ctx.cast::<Pairs>()).push((copy(key), copy(value)));
    }
}
pub fn pairs(network: bool, cpu_only: bool, privacy: bool) -> Pairs {
    let mut out = Pairs::new();
    let ptr = (&raw mut out).cast();
    // SAFETY: out stays live and exclusively available to append until return.
    unsafe {
        if network {
            qf_network(ptr, append);
        } else {
            qf_identity(ptr, append, cpu_only.into(), privacy.into());
        }
    }
    out
}
pub fn metric(i: i32) -> Option<u64> {
    // SAFETY: scalar query, unknown indices return -1.
    u64::try_from(unsafe { qf_metric(i) }).ok()
}
pub fn disk(path: &CStr) -> Option<[u64; 3]> {
    let mut data = [0; 3];
    // SAFETY: path is terminated and the adapter writes exactly three u64s on success.
    (unsafe { qf_disk(path.as_ptr(), data.as_mut_ptr()) } == 0).then_some(data)
}
pub fn threads(fd: BorrowedFd<'_>) -> Option<u64> {
    // SAFETY: borrowed descriptor lives through the synchronous read-only devctl.
    u64::try_from(unsafe { qf_threads(fd.as_raw_fd()) }).ok()
}

unsafe extern "C" {
    fn qf_width() -> i32;
}
pub fn width() -> usize {
    // SAFETY: no caller pointers. The adapter owns the ioctl buffer.
    unsafe { qf_width() as usize }
}

unsafe extern "C" {
    fn qf_channels(fd: i32) -> i32;
    fn qf_status(fd: i32, first: u32, out: *mut u32) -> i32;
}
pub fn channels(fd: BorrowedFd<'_>) -> Option<u64> {
    // SAFETY: descriptor remains borrowed throughout the count query.
    u64::try_from(unsafe { qf_channels(fd.as_raw_fd()) }).ok()
}
pub fn status(fd: BorrowedFd<'_>, first: u32) -> Option<[u32; 4]> {
    let mut data = [0; 4];
    // SAFETY: live descriptor and four writable u32 entries, copied before return.
    (unsafe { qf_status(fd.as_raw_fd(), first, data.as_mut_ptr()) } == 0 && data[0] >= first)
        .then_some(data)
}

unsafe extern "C" {
    fn qf_trace_support() -> i32;
    fn qf_irqs(fd: i32) -> i32;
    fn qf_connections(pid: i32, limit: i32) -> i32;
    fn qf_syspage(field: i32) -> i32;
    fn qf_fstype(path: *const c_char, dst: *mut c_char, size: usize) -> i32;
}
pub fn instrumentation() -> &'static str {
    // SAFETY: the no-argument adapter only queries instrumentation support.
    match unsafe { qf_trace_support() } {
        1 => "Supported",
        0 => "Unsupported",
        _ => "N/A",
    }
}
pub fn irqs(fd: BorrowedFd<'_>) -> Option<u64> {
    // SAFETY: descriptor remains live for the query and the C code owns the count.
    u64::try_from(unsafe { qf_irqs(fd.as_raw_fd()) }).ok()
}
pub fn connections(pid: i32, limit: i32) -> i32 {
    // SAFETY: scalar inputs only. No buffers or connection handles are retained.
    unsafe { qf_connections(pid, limit) }
}
pub fn syspage(field: i32) -> Option<u64> {
    // SAFETY: adapter reads SDK-defined fields and returns a scalar.
    u64::try_from(unsafe { qf_syspage(field) }).ok()
}
pub fn fstype(path: &CStr) -> Option<String> {
    let mut buf = [0u8; 64];
    // SAFETY: live C string and writable buffer of the advertised length.
    if unsafe { qf_fstype(path.as_ptr(), buf.as_mut_ptr().cast(), buf.len()) } != 0 {
        return None;
    }
    Some(
        CStr::from_bytes_until_nul(&buf)
            .ok()?
            .to_string_lossy()
            .into_owned(),
    )
}
