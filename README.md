# rust-turbo-monitor

Monitor sistem ultra-ringan berbasis Rust native (tanpa runtime tambahan, binary release dioptimasi ukuran & kecepatan dengan `opt-level = 3`, `lto = true`, `strip = true`).

## Build & Run
```bash
cargo build --release
./target/release/rust-turbo-monitor
```

## CI
Validasi build otomatis via GitHub Actions (`.github/workflows/ci.yml`).
