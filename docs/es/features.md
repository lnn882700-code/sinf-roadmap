# Features y plataformas

## Features de Cargo

| Feature | Por defecto | Propósito |
|---|---|---|
| `hardware` | sí | Inventario hardware: firmware, PCI, USB, energía, sensores, pantallas y almacenamiento. |
| `component` | sí | Componentes de hardware y sensores. |
| `disk` | sí | Discos y uso de disco. |
| `gpu` | sí | Información de GPU. |
| `network` | sí | Interfaces de red y tráfico. |
| `system` | sí | Sistema, CPU, memoria y procesos. |
| `user` | sí | Usuarios y grupos. |
| `serde` | no | `Serialize`/`Deserialize` para tipos públicos. |
| `multithread` | no | Refresco en paralelo con `rayon`. |
| `apple-sandbox` | no | Evita APIs restringidas por Apple. |
| `linux-tmpfs` | no | Incluye puntos de montaje tmpfs en la lista de discos. |
| `debug` | no | Salida de depuración (`sinf_debug!`). |
| `fuzzing` | no | Helpers ocultos para el harness `fuzz/`; no es API pública. |

Ejemplo:

```bash
cargo build --no-default-features --features system,disk
```

## Plataformas soportadas

| Plataforma | Backend |
|---|---|
| Linux / Android / Raspberry Pi | `src/platform/linux` |
| macOS / iOS | `src/platform/apple` (shared) |
| FreeBSD | `src/platform/freebsd` |
| NetBSD | `src/platform/netbsd` |
| FreeBSD + NetBSD helpers | `src/platform/bsd` |
| Windows | `src/platform/windows` |

Los objetivos no soportados se rechazan en tiempo de compilación con un error claro.

## Notas por plataforma

- **Contenedores Linux y WSL** pueden no exponer los dispositivos
  `hwmon`/`thermal` del host; los componentes pueden quedar vacíos o no
  coincidir con el host.
- **Sandbox de Apple**: usa `apple-sandbox` para evitar APIs restringidas en builds de App Store.
- **Raspberry Pi**: la compilación cruzada suele ser más rápida que compilar en
  el dispositivo. Ver [CONTRIBUTING.md](../../CONTRIBUTING.md#cross-compilation-raspberry-pi-example).
- **Inventario hardware** está implementado actualmente en Linux; el resto de
  plataformas devuelve `Error::Unsupported` o campos vacíos.
