# Referencia de la API

`sinf` expone un módulo público por dominio. Cada módulo se activa con su
feature de Cargo y puede usarse de forma independiente. El rustdoc es la
referencia de métodos; esta página resume la superficie pública y los patrones
comunes.

## Módulos

| Módulo | Feature | Tipos principales |
|---|---|---|
| `sinf::hardware` | `hardware` | `Hardware`, `Bios`, `Board`, `Chassis`, `MemoryDevice`, `NetworkDevice`, `PciDevice`, `UsbDevice`, `Battery`, `Sensor`, `SensorKind`, `Display`, `StorageDevice` |
| `sinf::system` | `system` | `System`, `Process`, `Cpu`, `Motherboard`, `Product`, `Pid`, `RefreshKind`, `CpuRefreshKind`, `MemoryRefreshKind`, `ProcessRefreshKind`, `ProcessesToUpdate`, `UpdateKind`, `ProcessStatus`, `Signal`, `LoadAvg`, `CGroupLimits`, `KillError`, `ThreadKind` |
| `sinf::disk` | `disk` | `Disk`, `Disks`, `DiskKind`, `DiskRefreshKind` |
| `sinf::component` | `component` | `Component`, `Components` |
| `sinf::gpu` | `gpu` | `Gpu`, `Gpus`, `PCI` |
| `sinf::network` | `network` | `Networks`, `NetworkData`, `MacAddr`, `IpNetwork`, `InterfaceOperationalState` |
| `sinf::user` | `user` | `User`, `Users`, `Group`, `Groups` |
| `sinf::common` | compartido | `DiskUsage`, `Uid`, `Gid` |
| `sinf::prelude` | compartido | Re-exports de conveniencia |
| `sinf::Error` | compartido | Tipo de error |


## Ubicación del código

| Módulo público | Código |
|---|---|
| `sinf::system` | `src/system/` |
| `sinf::disk` | `src/disk/` |
| `sinf::component` | `src/component/` |
| `sinf::gpu` | `src/gpu/` |
| `sinf::network` | `src/network/` |
| `sinf::user` | `src/user/` |
| `sinf::hardware` | `src/hardware/` |
| `sinf::common` | `src/common/` |
| `sinf::prelude` | `src/prelude.rs` |
| `sinf::fuzzing` | oculto para `fuzz/` |

Los módulos públicos se conectan en `src/lib.rs`. Usan
`#![forbid(unsafe_code)]`; el acceso al SO está detrás de la frontera segura
descrita en [convenciones estructurales](structure.md#frontera-de-seguridad-ffi).

## Errores

Los constructores que pueden fallar devuelven `Result<T, sinf::Error>`. Los
métodos de refresco devuelven `()` o un contador, según se documenta en cada
método; si un refresco falla, se conserva el snapshot anterior sin hacer panic.

- `Error::Unsupported`: el objetivo o la feature no puede dar la información.
- `Error::Io`: error de E/S leyendo la fuente subyacente.
- `Error::Other`: cualquier otro error del backend.

## Inventario hardware

`Hardware::new()` devuelve un snapshot con firmware (BIOS/placa/chasis y
módulos de memoria SMBIOS), dispositivos PCI, USB, baterías, sensores,
pantallas y dispositivos de almacenamiento. `Hardware::refresh()` lo recarga.

El inventario está implementado en Linux mediante sysfs/procfs; el resto de
plataformas devuelve `Error::Unsupported`. Si faltan permisos o drivers, los
campos o listas quedan vacíos, no falla la llamada completa.

## System

`System` contiene el estado refrescable. Mantén una instancia viva en lugar de
recrearla:

```rust
use sinf::system::{RefreshKind, System};

let mut sys = System::new_with_specifics(RefreshKind::everything())?;
sys.refresh_all();
```

Grupos de métodos:

- Construcción: `new`, `new_all`, `new_with_specifics`.
- Refresco: `refresh_all`, `refresh_specifics`, `refresh_memory_specifics`,
  `refresh_cpu_*`, `refresh_processes*`.
- Procesos: `processes`, `process`, `processes_by_name`,
  `processes_by_exact_name`.
- CPU: `cpus`, `global_cpu_usage`.
- Memoria: `total_memory`, `free_memory`, `available_memory`, `used_memory`,
  `total_swap`, `free_swap`, `used_swap`, `cgroup_limits`.
- Información estática: `name`, `kernel_version`, `os_version`,
  `long_os_version`, `distribution_id`, `distribution_id_like`,
  `kernel_long_version`, `host_name`, `cpu_arch`, `uptime`, `boot_time`,
  `load_average`, `physical_core_count`, `open_files_limit`.

`Process` expone identidad, línea de comandos, ejecutable, cwd, root, entorno,
memoria, CPU, uso de disco, estado, UIDs/GIDs, tareas y operaciones de señal.
Las tareas (hilos) se excluyen por defecto; actívalas con
`ProcessRefreshKind::with_tasks()`.
`Cpu` expone nombre, marca, vendor, frecuencia y uso.

Los refresh kinds seleccionan qué se refresca. Empieza en `nothing` y añade lo
necesario; `everything` refresca todo lo soportado.

## Colecciones

`Disks`, `Components`, `Gpus`, `Users`, `Groups` y `Networks` siguen el mismo
patrón:

- `new()` crea una colección vacía.
- `new_with_refreshed_list()` la crea y refresca.
- `refresh(...)` la actualiza.
- Implementan `Deref` a slice (o mapa para `Networks`) e `IntoIterator` para
  `&` y `&mut` cuando aplica.
- `From<Collection> for Vec<T>` está disponible en la mayoría.

```rust
use sinf::disk::Disks;

let disks = Disks::new_with_refreshed_list()?;
for disk in &disks {
    println!("{:?}", disk.name());
}
```

## Discos

`Disk` expone `kind`, `id`, `name`, `file_system`, `mount_point`,
`total_space`, `available_space`, `is_removable`, `is_read_only`, `usage`,
`refresh` y `refresh_specifics`.

`DiskRefreshKind` selecciona `kind`, `storage`, `io_usage` y `network`. Los
montajes de red se excluyen por defecto; activar `network` puede colgar en
Linux con montajes CIFS/NFS hard.

## Red

`Networks` es un mapa de nombre de interfaz (`OsString`) a `NetworkData`.
`NetworkData` expone contadores de bytes/paquetes/errores, `mac_address`,
`ip_networks`, `mtu`, `transmit_link_speed`, `receive_link_speed` y
`operational_state`. Los contadores delta (`received`, `transmitted`, ...)
requieren dos refrescos; los totales (`total_received`, ...) son acumulados.

`MacAddr` e `IpNetwork` implementan `FromStr` y `Display`.
`InterfaceOperationalState` refleja los estados de interfaz de RFC 2863.

## Usuarios y grupos

`Users` y `Groups` listan la base local de usuarios/grupos. `User` y `Group`
exponen `id` y `name`; `User` también `group_id` (un `Option`, ya que el grupo
primario puede no estar disponible) y `groups()`.
`Users::get_user_by_id` resuelve un UID de proceso cuando la base está cargada.
`Uid` y `Gid` viven en `sinf::common` e implementan `Deref`, `FromStr` y
`TryFrom<usize>` cuando la plataforma lo permite. En Windows ambos envuelven un
security identifier (SID); `Group::id` es el SID del grupo y `User::group_id`
devuelve `Some(SID)` cuando se puede resolver el grupo primario.

## Componentes y GPUs

`Component` expone `temperature`, `max`, `critical`, `label`, `id` y
`refresh`. Los valores pueden ser `None` si la plataforma o el driver no
exponen el sensor.

`Gpu` expone `pci`, `vendor`, `model`, `usage`, `total_memory` y
`used_memory`. El soporte depende de la plataforma y los drivers; las GPUs
Apple M-series usan una dirección PCI sintética. Los nombres de vendor salen de
la [tabla de IDs PCI](reference/pci-vendor-ids.md).

## serde

Con la feature `serde`, los snapshots en vivo implementan `Serialize` y los
tipos de valor implementan `Serialize` y `Deserialize`. Consulta
[soporte de serde](serde.md) para los nombres estables, la representación de
identificadores y las notas de privacidad.

## Hilos

Los snapshots son `Send` y `Sync` en las plataformas soportadas, pero el estado
opaco de plataforma puede imponer restricciones adicionales. La feature
`multithread` activa refrescos paralelos con `rayon`; si no, son secuenciales.
El uso de CPU y procesos requiere al menos `MINIMUM_CPU_UPDATE_INTERVAL` entre
lecturas.

## Soporte de plataformas

| Plataforma | Backend |
|---|---|
| Linux / Android / Raspberry Pi | `platform/linux` |
| FreeBSD | `platform/freebsd` |
| NetBSD | `platform/netbsd` |
| macOS / iOS | `platform/apple` |
| Windows | `platform/windows` |


Ver [features.md](features.md) para la matriz de features y
[structure.md](structure.md) para la organización del código.
