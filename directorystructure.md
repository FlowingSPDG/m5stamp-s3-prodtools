# Directory Structure

```
m5stamp-s3-prodtools/
├── board/                 # Cardputer ADV HAL (display, keyboard, home, battery)
├── prodtools-shell/       # Splash, header, menu, navigator
├── prodtools-storage/     # NVS WiFi / app settings
├── firmware/              # Main binary (apps, network tasks)
├── assets/                # Embedded splash logo
├── technologystack.md
└── directorystructure.md
```

## firmware/src

| Module | Purpose |
|--------|---------|
| `main.rs` | Init, spawn tasks, run navigator |
| `net/wifi.rs` | Wi-Fi connection + stack |
| `net/ntp.rs` | SNTP time sync |
| `net/vmix_transport.rs` | Embassy TCP → edge_studiocoast_vmix traits |
| `net/vmix_task.rs` | vMix connection loop |
| `apps/timer.rs` | Production timer |
| `apps/vmix.rs` | vMix monitor UI |
| `apps/atem.rs` | ATEM monitor (or stub) |
| `apps/settings.rs` | WiFi configuration |
