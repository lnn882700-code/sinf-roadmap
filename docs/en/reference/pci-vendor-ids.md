# PCI vendor IDs

The embedded vendor table maps a 16-bit PCI vendor ID to a vendor name. It is
used by `Gpu::vendor()` when the OS does not provide a name, and as a fallback
on Linux when `/usr/share/hwdata/pci.ids` is unavailable.

## Layout

| Path | Range |
|---|---|
| `src/gpu/vendor/mod.rs` | Public lookup entry point |
| `src/gpu/vendor/ids/mod.rs` | Range dispatch and binary search |
| `src/gpu/vendor/ids/below_1000.rs` | `0x0000..=0x0fff` |
| `src/gpu/vendor/ids/range_1000_13ff.rs` | `0x1000..=0x13ff` |
| `src/gpu/vendor/ids/range_1400_17ff.rs` | `0x1400..=0x17ff` |
| `src/gpu/vendor/ids/range_1800_1bff.rs` | `0x1800..=0x1bff` |
| `src/gpu/vendor/ids/range_1c00_1fff.rs` | `0x1c00..=0x1fff` |
| `src/gpu/vendor/ids/range_2000_3fff.rs` | `0x2000..=0x3fff` |
| `src/gpu/vendor/ids/range_4000_7fff.rs` | `0x4000..=0x7fff` |
| `src/gpu/vendor/ids/range_8000_ffff.rs` | `0x8000..=0xffff` |

Each range is a `static &[(u32, &str)]` sorted by vendor ID. The dispatcher
selects one range and performs a binary search, so lookup is allocation-free.

## Data source

The names follow the public [pci.ids](https://pci-ids.ucw.cz/) database. The
table is embedded to keep offline and sandboxed builds useful; it is not read
from the network at runtime. Check the upstream project for its license and
update terms before redistributing a modified table.

## Updating the table

1. Add or update the entry in the matching range file.
2. Keep entries sorted by ascending ID and keep IDs unique.
3. Use lowercase hexadecimal with the `0x` prefix.
4. Run `cargo test --lib gpu::vendor` and the cross-platform checks.

The table is data, not logic: do not add comments inside it and do not move it
back into a single file. The range split keeps reviews and diffs local.
