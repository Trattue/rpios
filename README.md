# rpios

Attempt at writing an operating system for the Raspberry Pi 3B+.

## Development

Requires cargo-make:

```shell
cargo install --force cargo-make
```

Building the project:

```shell
cargo make
```

Executing in QEMU (requires qemu-system-aarch64):

```shell
cargo make qemu
```
