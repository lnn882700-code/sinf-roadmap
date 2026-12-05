# Lectura de componentes hardware

```rust,no_run
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use sinf::component::Components;

let components = Components::new_with_refreshed_list()?;
for component in &components {
    println!(
        "{:?}: {:?}°C (max {:?}°C)",
        component.label(),
        component.temperature(),
        component.max(),
    );
}
# Ok(())
# }
```

No todas las plataformas exponen todos los sensores; los valores no disponibles son `None`.

## Identificadores

`Component::id()` es razonablemente único, pero viene del kernel y puede
cambiar cuando cambia el hardware o tras un reinicio:

| SO | ID calculado por `sinf` | Ejemplo |
|---|---|---|
| Linux/hwmon | archivo hwmon concatenado con el índice de temperatura | `hwmon0_1` |
| Linux/thermal | nombre del archivo thermal | `thermal_zone0` |
| FreeBSD | `cpu_` + índice del núcleo | `cpu_1` |
| macOS/arm | ID de serie del driver HID | |
| macOS/x86 | ID técnico enviado al SO | `TXCX` |
| Windows | `Computer` (igual que el label) | `Computer` |
| App Store / desconocido | no disponible | `None` |

Identificadores macOS x86: `TXCX`/`TXCx` (CPU PECI, iMac/MacBook), `TC0P`
(proximidad de CPU), `TG0P` (GPU), `TB0T` (batería).

## Labels

En Linux, los labels se construyen con los valores `hwmon` disponibles (formato
inspirado en `sensors`; puede cambiar):

| name | label | device_model | id_sensor | Label |
|---|---|---|---|---|
| sí | sí | sí | sí | `"{name} {label} {device_model}"` |
| sí | sí | no | sí | `"{name} {label}"` |
| sí | no | sí | sí | `"{name} {device_model}"` |
| sí | no | no | sí | `"{name} temp{id}"` |
