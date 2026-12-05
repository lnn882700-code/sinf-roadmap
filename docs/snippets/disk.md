# Reading disk information

```rust,no_run
# fn main() -> Result<(), Box<dyn std::error::Error>> {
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
# Ok(())
# }
```

For read/write counters, keep the `Disks` instance and refresh it periodically:

```rust,no_run
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use sinf::disk::Disks;

let mut disks = Disks::new_with_refreshed_list()?;
loop {
    std::thread::sleep(std::time::Duration::from_secs(1));
    disks.refresh(true);
    for disk in &disks {
        println!("{:?}: {:?}", disk.name(), disk.usage());
    }
}
# Ok(())
# }
```
