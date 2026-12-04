# Lectura de información de GPU

```rust,ignore
use sinf::gpu::Gpus;

let gpus = Gpus::new_with_refreshed_list()?;
for gpu in &gpus {
    println!(
        "{:?} ({:?}): {} / {} bytes at {}%",
        gpu.model(),
        gpu.vendor(),
        gpu.used_memory(),
        gpu.total_memory(),
        gpu.usage(),
    );
    println!("pci: {:?}", gpu.pci());
}
```

El soporte de GPU depende de la plataforma y de los drivers disponibles. Las
GPUs Apple M-series reportan una dirección PCI sintética.
