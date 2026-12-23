# rpios

Attempt at writing an operating system for the Raspberry Pi 3B+.

## Development

Requires cargo-make and cargo-binutils:

```shell
rustup component add llvm-tools
cargo install cargo-binutils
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

## Deployment

From https://github.com/raspberrypi/firmware/tree/master/boot:

- bootcode.bin
- fixup.dat
- start.elf
