# m5stamp-s3-prodtools

Production tools firmware for **M5Stack Cardputer ADV** (Rust / Embassy).

## Apps

1. **Production Timer** — stopwatch + NTP clock
2. **vMix** — Tally / ACTS monitor via [`edge-studiocoast-vmix`](../edge-studiocoast-vmix)
3. **ATEM** — ME PGM/PVW monitor via [`edge-bmd-atem`](../edge-bmd-atem)
4. **Settings** — WiFi credentials (NVS)

## Build

Requires [espup](https://github.com/esp-rs/espup) (`rust-toolchain.toml` uses the `esp` channel).

```bash
cd firmware
cargo build --release
cargo espflash flash --monitor
```

Configure WiFi from the Settings app on device, or set before build via NVS after first flash.

## Layout

See [directorystructure.md](directorystructure.md) and [technologystack.md](technologystack.md).
