# Lectura de información de discos

```rust,ignore
use sinf::disk::Disks;

let disks = Disks::new_with_refreshed_list()?;
for disk in &disks {
    println!(
        "{:?} {:?}: {} / {} bytes",
        disk.name(),
        disk.file_system(),
        disk.available_space(),
        disk.total_space(),
    );
}
```

Para contadores de lectura/escritura, conserva la instancia `Disks` y
refréscala periódicamente:

```rust,ignore
let mut disks = Disks::new_with_refreshed_list()?;
loop {
    std::thread::sleep(std::time::Duration::from_secs(1));
    disks.refresh(true);
    for disk in &disks {
        println!("{:?}: {:?}", disk.name(), disk.usage());
    }
}
```
