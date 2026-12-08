# Equiset

Çevrimdışı, tek HTML dosyası olarak çalışan araç (Rust çekirdeği, WASM, React/Vite). Bu depo Faz 0 iskeletidir.

## Gereken araçlar

Sürümler depodaki dosyalardan okunur:

- Rust: `rust-toolchain.toml` (1.100.1; `wasm32-unknown-unknown` hedefi ve rustfmt/clippy otomatik kurulur)
- Node: `.nvmrc` (26.12.0)
- pnpm: kök `package.json` içindeki `packageManager` alanı (12.28.0)
- wasm-pack: `tools.env` içindeki `WASM_PACK_VERSION` (`cargo install wasm-pack --locked --version 0.15.1`)
- binaryen (wasm-opt): `tools.env` içindeki `BINARYEN_VERSION` (version_134; macOS'ta `brew install binaryen`)

## Kurulum

```sh
pnpm install
cargo test --workspace
```

## Komutlar

Aşağıdakiler sonraki görevlerde eklenecektir:

- `pnpm build`: WASM ve arayüzü derleyip tek HTML dosyası üretir
- `pnpm test:e2e`: uçtan uca testler
- `pnpm ci:yerel`: CI adımlarını yerelde çalıştırır
- `cargo run -p equiset-testdata-gen`: sentetik test verisi üretir
