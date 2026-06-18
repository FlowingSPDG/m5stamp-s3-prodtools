# Technology Stack

## Target

- **Board:** M5Stack Cardputer ADV (Stamp-S3A)
- **MCU:** ESP32-S3FN8 (8 MB Flash, no PSRAM)
- **Display:** ST7789V2 240×135
- **Keyboard:** TCA8418 (I²C 0x34)

## Rust / Embassy

| Crate | Version | Role |
|-------|---------|------|
| `esp-hal` | ~1.1 | HAL (esp32s3, unstable) |
| `esp-rtos` | ~0.3 | Embassy executor integration |
| `esp-radio` | ~0.18 | Wi-Fi |
| `esp-alloc` | ~0.10 | Heap for Wi-Fi |
| `embassy-executor` | ~0.10 | Async tasks |
| `embassy-time` | ~0.5 | Timers |
| `embassy-net` | ~0.9 | TCP/UDP, DHCP |
| `embassy-sync` | ~0.6 | Mutex, Signal, Channel |

## UI / Input

- `mipidsi`, `embedded-graphics`, `embedded-text`
- `cardputer-adv-keyboard`

## Protocols

- `edge_studiocoast_vmix` — vMix TCP (path: `../edge-studiocoast-vmix`)
- `edge_bmd_atem` — ATEM UDP (git: MikanseiLaboratory/edge-bmd-atem)

## Toolchain

- `rust-toolchain.toml` → `esp` channel
- Flash: `espflash`
