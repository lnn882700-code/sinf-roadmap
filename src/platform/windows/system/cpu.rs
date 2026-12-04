use super::*;

impl SystemInner {
    fn initialize_cpu_counters(&mut self, refresh_kind: CpuRefreshKind) {
        if let Some(ref mut query) = self.query {
            let total_key = r"\Processor(_Total)\% Idle Time";
            if query.add_english_counter(total_key) {
                self.cpus.global.key_used = Some(KeyHandler::new(total_key.to_owned()));
            }
            for (pos, proc_) in self.cpus.iter_mut(refresh_kind).enumerate() {
                let key = format!(r"\Processor({pos})\% Idle Time");
                if query.add_english_counter(&key) {
                    *get_key_used(proc_) = Some(KeyHandler::new(key));
                }
            }
        }
    }

    pub(crate) fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus.init_if_needed(refresh_kind);
        if refresh_kind.frequency() {
            self.cpus.get_frequencies();
        }

        // The PDH query computes cpu_usage, and opening it the first time is slow.
        if !refresh_kind.usage() {
            return;
        }

        if self.query.is_none() {
            self.query = Query::new(false);
            self.initialize_cpu_counters(refresh_kind);
        // When the CPU performance counters cannot be opened because the performance counter registry is in an invalid state, recreate the query at the next CPU
        } else if self.cpus.global.key_used.is_none() {
            self.query = Query::new(true);
            self.initialize_cpu_counters(refresh_kind);
        }
        if let Some(ref mut query) = self.query {
            query.refresh();
            if let Some(ref key_used) = self.cpus.global.key_used {
                #[allow(clippy::single_match)]
                match query.get(&key_used.unique_id) {
                    Some(total_idle_time) => {
                        self.cpus.global.set_cpu_usage(100.0 - total_idle_time);
                    }
                    None => sinf_debug!("global_key_idle disappeared"),
                }
            }
            for cpu in self.cpus.iter_mut(refresh_kind) {
                if let Some(ref key_used) = *get_key_used(cpu) {
                    #[allow(clippy::single_match)]
                    match query.get(&key_used.unique_id) {
                        Some(idle_time) => {
                            cpu.inner.set_cpu_usage(100.0 - idle_time);
                        }
                        None => sinf_debug!("key_used disappeared"),
                    }
                }
            }
        }
    }

    pub(crate) fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus = CpusWrapper::new();
        self.refresh_cpu_specifics(refresh_kind);
    }

    pub(crate) fn global_cpu_usage(&self) -> f32 {
        self.cpus.global_cpu_usage()
    }

    pub(crate) fn cpus(&self) -> &[Cpu] {
        self.cpus.cpus()
    }
}
