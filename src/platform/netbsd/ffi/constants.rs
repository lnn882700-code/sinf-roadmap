#![allow(dead_code, non_camel_case_types)]

use libc::{c_int, c_void};

pub(crate) const SIDL: u64 = 1;
pub(crate) const SACTIVE: u64 = 2;
pub(crate) const SDYING: u64 = 3;
pub(crate) const SSTOP: u64 = 4;
pub(crate) const SZOMB: u64 = 5;
pub(crate) const SDEAD: u64 = 6;

pub(crate) const LSIDL: i8 = 1;
pub(crate) const LSRUN: i8 = 2;
pub(crate) const LSSLEEP: i8 = 3;
pub(crate) const LSSTOP: i8 = 4;
pub(crate) const LSZOMB: i8 = 5;
pub(crate) const LSONPROC: i8 = 7;
pub(crate) const LSSUSPENDED: i8 = 8;

pub(crate) const KVM_NO_FILES: c_int = c_int::MIN;
pub(crate) const _POSIX2_LINE_MAX: usize = 2048;

pub(crate) const L_SYSTEM: u64 = 0x00000200;
pub(crate) const P_SYSTEM: u64 = L_SYSTEM;

pub(crate) const CTL_KERN: c_int = 1;
pub(crate) const CTL_VM: c_int = 2;
pub(crate) const CTL_VFS: c_int = 3;
pub(crate) const CTL_NET: c_int = 4;
pub(crate) const CTL_DEBUG: c_int = 5;
pub(crate) const CTL_HW: c_int = 6;

pub(crate) const HW_MACHINE: c_int = 1;
pub(crate) const HW_MODEL: c_int = 2;
pub(crate) const HW_NCPU: c_int = 3;
pub(crate) const HW_BYTEORDER: c_int = 4;
pub(crate) const HW_PHYSMEM: c_int = 5;
pub(crate) const HW_USERMEM: c_int = 6;
pub(crate) const HW_PAGESIZE: c_int = 7;
pub(crate) const HW_DISKNAMES: c_int = 8;
pub(crate) const HW_IOSTATS: c_int = 9;
pub(crate) const HW_MACHINE_ARCH: c_int = 10;
pub(crate) const HW_ALIGNBYTES: c_int = 11;
pub(crate) const HW_CNMAGIC: c_int = 12;
pub(crate) const HW_PHYSMEM64: c_int = 13;
pub(crate) const HW_USERMEM64: c_int = 14;
pub(crate) const HW_IOSTATNAMES: c_int = 15;
pub(crate) const HW_NCPUONLINE: c_int = 16;

pub(crate) const CP_USER: usize = 0;
pub(crate) const CP_NICE: usize = 1;
pub(crate) const CP_SYS: usize = 2;
pub(crate) const CP_INTR: usize = 3;
pub(crate) const CP_IDLE: usize = 4;
pub(crate) const CPUSTATES: usize = 5;

pub(crate) const VM_UVMEXP2: c_int = 5;

pub(crate) type kvm_t = c_void;
pub(crate) type u_quad_t = u64;

pub(crate) const KERN_PROC_PATHNAME: c_int = 5;
pub(crate) const KERN_PROC_CWD: c_int = 6;

pub(crate) const IOSTATNAMELEN: usize = 16;
