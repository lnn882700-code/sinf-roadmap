use crate::{
    CpuRefreshKind, Error, MemoryRefreshKind, Pid, Process, ProcessRefreshKind, ProcessesToUpdate,
    RefreshKind, SystemInner, UpdateKind,
};
use std::collections::HashMap;

/// Holds system information such as processes, memory and CPU.
#[doc = include_str!("../../docs/snippets/system.md")]
pub struct System {
    pub(crate) inner: SystemInner,
}

impl System {
    /// Creates a [`System`] instance with nothing loaded.
    pub fn new() -> Result<Self, Error> {
        Self::new_with_specifics(RefreshKind::nothing())
    }

    /// Creates a [`System`] instance with everything loaded.
    pub fn new_all() -> Result<Self, Error> {
        Self::new_with_specifics(RefreshKind::everything())
    }

    /// Creates a [`System`] instance and refreshes the data selected by the given [`RefreshKind`].
    pub fn new_with_specifics(refreshes: RefreshKind) -> Result<Self, Error> {
        let mut s = Self {
            inner: SystemInner::new()?,
        };
        s.refresh_specifics(refreshes);
        Ok(s)
    }

    /// Refreshes the domains selected by the given [`RefreshKind`].
    pub fn refresh_specifics(&mut self, refreshes: RefreshKind) {
        if let Some(kind) = refreshes.memory() {
            self.refresh_memory_specifics(kind);
        }
        if let Some(kind) = refreshes.cpu() {
            self.refresh_cpu_specifics(kind);
        }
        if let Some(kind) = refreshes.processes() {
            self.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        }
    }

    /// Refreshes all system and process information.
    pub fn refresh_all(&mut self) {
        self.refresh_specifics(RefreshKind::everything());
    }

    /// Refreshes RAM and SWAP usage.
    pub fn refresh_memory(&mut self) {
        self.refresh_memory_specifics(MemoryRefreshKind::everything())
    }

    /// Refreshes the selected system memory information.
    pub fn refresh_memory_specifics(&mut self, refresh_kind: MemoryRefreshKind) {
        self.inner.refresh_memory_specifics(refresh_kind)
    }

    /// Refreshes CPU usage.
    pub fn refresh_cpu_usage(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage())
    }

    /// Refreshes CPU frequency information.
    pub fn refresh_cpu_frequency(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::nothing().with_frequency())
    }

    /// Refreshes the CPU list.
    pub fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.inner.refresh_cpu_list(refresh_kind);
    }

    /// Refreshes all CPU information.
    pub fn refresh_cpu_all(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::everything())
    }

    /// Refreshes the selected CPU information.
    pub fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.inner.refresh_cpu_specifics(refresh_kind)
    }

    /// Fetches all processes and updates each process and its tasks.
    pub fn refresh_processes(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        remove_dead_processes: bool,
    ) -> usize {
        self.refresh_processes_specifics(
            processes_to_update,
            remove_dead_processes,
            ProcessRefreshKind::nothing()
                .with_memory()
                .with_cpu()
                .with_disk_usage()
                .with_exe(UpdateKind::OnlyIfNotSet),
        )
    }

    /// Fetches all processes and updates the selected information.
    pub fn refresh_processes_specifics(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        remove_dead_processes: bool,
        refresh_kind: ProcessRefreshKind,
    ) -> usize {
        // FIXME: Replace the slice with a `&HashSet<Pid>`.
        let mut data;
        let processes_to_update = match processes_to_update {
            ProcessesToUpdate::All => ProcessesToUpdate::All,
            ProcessesToUpdate::Some(pids) => {
                data = pids.to_vec();
                data.sort_unstable();
                data.dedup();
                ProcessesToUpdate::Some(data.as_slice())
            }
        };
        let nb_updated = self
            .inner
            .refresh_processes_specifics(processes_to_update, refresh_kind);

        // FIXME: This code is poor.
        cfg_select! {
            all(windows, feature = "gpu") => {
                fn update_and_remove(
                    pid: &Pid,
                    processes: &mut HashMap<Pid, Process>,
                    gpu_query: &mut Option<crate::sys::cpu::Query>,
                ) {
                    if let Some(proc) = processes.get_mut(pid) {
                        let updated = proc.inner.switch_updated();
                        if !updated {
                            proc.inner.remove_counter(gpu_query);
                            processes.remove(pid);
                        }
                    }
                }
                fn update(
                    pid: &Pid,
                    processes: &mut HashMap<Pid, Process>,
                    _gpu_query: &mut Option<crate::sys::cpu::Query>,
                ) {
                    if let Some(proc) = processes.get_mut(pid)
                        && !proc.inner.switch_updated()
                    {
                        proc.inner.set_nonexistent();
                    }
                }

                let mut gpu_query = self.inner.gpu_query.take();
                let processes = self.inner.processes_mut();
                match processes_to_update {
                    ProcessesToUpdate::All => {
                        if remove_dead_processes {
                            processes.retain(|_, v| {
                                let to_keep = v.inner.switch_updated();
                                if !to_keep {
                                    v.inner.remove_counter(&mut gpu_query);
                                }
                                to_keep
                            });
                        } else {
                            for proc in processes.values_mut() {
                                proc.inner.switch_updated();
                            }
                        }
                    }
                    ProcessesToUpdate::Some(pids) => {
                        let call = if remove_dead_processes {
                            update_and_remove
                        } else {
                            update
                        };
                        for pid in pids {
                            call(pid, processes, &mut gpu_query);
                        }
                    }
                }
                self.inner.gpu_query = gpu_query;
            }
            _ => {
                fn update_and_remove(pid: &Pid, processes: &mut HashMap<Pid, Process>) {
                    let updated = if let Some(proc) = processes.get_mut(pid) {
                        proc.inner.switch_updated()
                    } else {
                        return;
                    };
                    if !updated {
                        processes.remove(pid);
                    }
                }
                fn update(pid: &Pid, processes: &mut HashMap<Pid, Process>) {
                    if let Some(proc) = processes.get_mut(pid)
                        && !proc.inner.switch_updated()
                    {
                        proc.inner.set_nonexistent();
                    }
                }

                let processes = self.inner.processes_mut();
                match processes_to_update {
                    ProcessesToUpdate::All => {
                        if remove_dead_processes {
                            processes.retain(|_, v| v.inner.switch_updated());
                        } else {
                            for proc in processes.values_mut() {
                                proc.inner.switch_updated();
                            }
                        }
                    }
                    ProcessesToUpdate::Some(pids) => {
                        let call = if remove_dead_processes {
                            update_and_remove
                        } else {
                            update
                        };
                        for pid in pids {
                            call(pid, processes);
                        }
                    }
                }
            }
        }
        nb_updated
    }
}
