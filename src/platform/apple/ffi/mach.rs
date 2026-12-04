// Since `libc` 0.2.190, these items are available only on macOS, even though iOS also has them.
unsafe extern "C" {
    static mach_task_self_: libc::mach_port_t;
    pub fn mach_host_self() -> libc::mach_port_t;
}

pub(crate) unsafe fn mach_task_self() -> libc::mach_port_t {
    unsafe { mach_task_self_ }
}
