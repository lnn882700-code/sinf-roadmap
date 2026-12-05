# Lectura de información de CPU

```rust,no_run
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use sinf::system::{CpuRefreshKind, RefreshKind, System};

let mut sys = System::new_with_specifics(
    RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
)?;

std::thread::sleep(sinf::system::MINIMUM_CPU_UPDATE_INTERVAL);
sys.refresh_cpu_usage();

for cpu in sys.cpus() {
    println!("{}: {}% @ {} MHz", cpu.name(), cpu.usage(), cpu.frequency());
}
# Ok(())
# }
```

El uso de CPU se calcula con la diferencia entre dos lecturas. Refrescar
demasiado rápido produce `0` (o el máximo en Linux); espera al menos
`MINIMUM_CPU_UPDATE_INTERVAL`.
