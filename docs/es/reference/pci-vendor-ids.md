# IDs de vendor PCI

La tabla embebida asocia un ID de vendor PCI de 16 bits con el nombre del
fabricante. La usa `Gpu::vendor()` cuando el SO no proporciona un nombre y como
fallback en Linux cuando `/usr/share/hwdata/pci.ids` no está disponible.

## Estructura

| Ruta | Rango |
|---|---|
| `src/gpu/vendor/mod.rs` | Punto de entrada público |
| `src/gpu/vendor/ids/mod.rs` | Despacho por rango y búsqueda binaria |
| `src/gpu/vendor/ids/below_1000.rs` | `0x0000..=0x0fff` |
| `src/gpu/vendor/ids/range_1000_13ff.rs` | `0x1000..=0x13ff` |
| `src/gpu/vendor/ids/range_1400_17ff.rs` | `0x1400..=0x17ff` |
| `src/gpu/vendor/ids/range_1800_1bff.rs` | `0x1800..=0x1bff` |
| `src/gpu/vendor/ids/range_1c00_1fff.rs` | `0x1c00..=0x1fff` |
| `src/gpu/vendor/ids/range_2000_3fff.rs` | `0x2000..=0x3fff` |
| `src/gpu/vendor/ids/range_4000_7fff.rs` | `0x4000..=0x7fff` |
| `src/gpu/vendor/ids/range_8000_ffff.rs` | `0x8000..=0xffff` |

Cada rango es un `static &[(u32, &str)]` ordenado por ID de vendor. El
despachador elige un rango y hace búsqueda binaria, así que el lookup no
reserva memoria.

## Origen de los datos

Los nombres siguen la base pública [pci.ids](https://pci-ids.ucw.cz/). La
tabla se embebe para que los builds offline y sandboxed sigan siendo útiles;
no se lee de la red en tiempo de ejecución. Revisa el proyecto upstream para su
licencia y condiciones de actualización antes de redistribuir una tabla
modificada.

## Actualizar la tabla

1. Añade o actualiza la entrada en el archivo del rango correspondiente.
2. Mantén las entradas ordenadas por ID ascendente y sin duplicados.
3. Usa hexadecimal en minúsculas con prefijo `0x`.
4. Ejecuta `cargo test --lib gpu::vendor` y los checks multiplataforma.

La tabla es datos, no lógica: no añadas comentarios dentro y no la vuelvas a
unir en un solo archivo. La división por rangos mantiene locales las revisiones
y los diffs.
