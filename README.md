# ENKI

ENKI is a Linux hand-gesture input pipeline for the Oberon ecosystem. Its
long-term design is camera capture, TFLite landmark inference, gesture
classification, and output through uinput or an Oberon Unix socket.

## Status

**Pre-alpha.** The active crate currently provides hand-skeleton data types
and geometry utilities. Camera capture, TFLite inference, gesture
classification, uinput output, and socket IPC are planned and are not yet
available in the root crate.

The legacy V1 experiment is retained under `archive/`; it is not part of the
active build or release surface.

## Requirements

- Rust 1.95 or newer
- A C compiler available as `cc` for native dependency builds

## Development

```bash
cargo fmt --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## Documentation

- [Architecture](docs/Architecture.md)
- [Design iterations](docs/Design.md)
- [Porting tracker](docs/PORTING.md)

## Safety Direction

Before the input/output pipeline is enabled, ENKI will validate landmark
values and message sizes, restrict socket permissions, and release injected
input on disconnect or processing failure.

## License

ENKI is licensed under the [MIT License](LICENSE).
