# Lectura de información de red

```rust,ignore
use sinf::network::Networks;

let networks = Networks::new_with_refreshed_list()?;
for (name, data) in &networks {
    println!(
        "{}: down {} B / up {} B",
        name.display(),
        data.total_received(),
        data.total_transmitted(),
    );
    println!("mac: {:?}", data.mac_address());
    for ip in data.ip_networks() {
        println!("ip: {ip}");
    }
}
```

`received()` y `transmitted()` devuelven el delta desde el refresco anterior;
`total_received()` y `total_transmitted()` devuelven contadores acumulados.
