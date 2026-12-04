#![allow(clippy::too_many_arguments)]

mod arm;
mod cpuinfo;
mod frequency;
mod inner;
mod topology;
mod values;
mod wrapper;

#[cfg(test)]
mod tests;

pub(crate) use self::inner::CpuInner;
pub(crate) use self::topology::get_physical_core_count;
pub(crate) use self::wrapper::CpusWrapper;
