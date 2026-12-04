use std::mem;
use std::ops::Deref;
use std::sync::Arc;

use libc::{host_processor_info, mach_port_t};

use crate::Cpu;
use crate::sys::ffi::mach_task_self;

pub(crate) struct UnsafePtr<T>(*mut T);

unsafe impl<T> Send for UnsafePtr<T> {}
unsafe impl<T> Sync for UnsafePtr<T> {}

impl<T> Deref for UnsafePtr<T> {
    type Target = *mut T;

    fn deref(&self) -> &*mut T {
        &self.0
    }
}

pub(crate) struct CpuData {
    pub(crate) cpu_info: UnsafePtr<i32>,
    pub(crate) num_cpu_info: u32,
}

impl CpuData {
    pub(crate) fn new(cpu_info: *mut i32, num_cpu_info: u32) -> Self {
        Self {
            cpu_info: UnsafePtr(cpu_info),
            num_cpu_info,
        }
    }
}

impl Drop for CpuData {
    fn drop(&mut self) {
        if self.cpu_info.0.is_null() {
            return;
        }
        let size = mem::size_of::<i32>() as u32 * self.num_cpu_info;
        unsafe {
            libc::vm_deallocate(mach_task_self(), self.cpu_info.0 as _, size as _);
        }
        self.cpu_info.0 = std::ptr::null_mut();
    }
}

pub(crate) struct CpuUsage {
    percent: f32,
    data: Arc<CpuData>,
    // The frequency cannot be set per CPU, so it is stored in the CPU usage.
    frequency: u64,
}

impl CpuUsage {
    pub(crate) fn new() -> Self {
        Self {
            percent: 0.,
            data: Arc::new(CpuData::new(std::ptr::null_mut(), 0)),
            frequency: 0,
        }
    }

    pub(crate) fn with_data(percent: f32, data: Arc<CpuData>, frequency: u64) -> Self {
        Self {
            percent,
            data,
            frequency,
        }
    }

    pub(crate) fn percent(&self) -> f32 {
        self.percent
    }

    pub(crate) fn set_cpu_usage(&mut self, value: f32) {
        self.percent = value;
    }

    pub(crate) fn data(&self) -> &Arc<CpuData> {
        &self.data
    }

    pub(crate) fn set_data(&mut self, data: Arc<CpuData>) {
        self.data = data;
    }

    pub(crate) fn frequency(&self) -> u64 {
        self.frequency
    }

    pub(crate) fn set_frequency(&mut self, frequency: u64) {
        self.frequency = frequency;
    }
}

#[inline]
fn get_in_use(cpu_info: *mut i32, offset: isize) -> i64 {
    unsafe {
        let user = *cpu_info.offset(offset + libc::CPU_STATE_USER as isize) as i64;
        let system = *cpu_info.offset(offset + libc::CPU_STATE_SYSTEM as isize) as i64;
        let nice = *cpu_info.offset(offset + libc::CPU_STATE_NICE as isize) as i64;

        user.saturating_add(system).saturating_add(nice)
    }
}

#[inline]
fn get_idle(cpu_info: *mut i32, offset: isize) -> i32 {
    unsafe { *cpu_info.offset(offset + libc::CPU_STATE_IDLE as isize) }
}

pub(crate) fn compute_usage_of_cpu(cpu: &Cpu, cpu_info: *mut i32, offset: isize) -> f32 {
    let old_cpu_info = cpu.inner.data().cpu_info.0;

    let (in_use, idle) = if std::ptr::eq(old_cpu_info, cpu_info) {
        (get_in_use(cpu_info, offset), get_idle(cpu_info, offset))
    } else {
        let new_in_use = get_in_use(cpu_info, offset);
        let old_in_use = get_in_use(old_cpu_info, offset);
        let new_idle = get_idle(cpu_info, offset);
        let old_idle = get_idle(old_cpu_info, offset);

        (
            new_in_use.saturating_sub(old_in_use),
            new_idle.saturating_sub(old_idle),
        )
    };
    let total = in_use.saturating_add(idle as _);
    let usage = (in_use as f32 / total as f32) * 100.;
    if usage.is_nan() { 0. } else { usage }
}

pub(crate) fn update_cpu_usage<F: FnOnce(Arc<CpuData>, *mut i32) -> (f32, usize)>(
    port: mach_port_t,
    global_cpu: &mut CpuUsage,
    f: F,
) {
    let mut num_cpu_u = 0u32;
    let mut cpu_info: *mut i32 = std::ptr::null_mut();
    let mut num_cpu_info = 0u32;

    unsafe {
        if host_processor_info(
            port,
            libc::PROCESSOR_CPU_LOAD_INFO,
            &mut num_cpu_u,
            &mut cpu_info,
            &mut num_cpu_info,
        ) == libc::KERN_SUCCESS
        {
            let (total_percentage, len) =
                f(Arc::new(CpuData::new(cpu_info, num_cpu_info)), cpu_info);
            global_cpu.set_cpu_usage(total_percentage / len as f32);
        } else {
            global_cpu.set_cpu_usage(0.);
        }
    }
}
