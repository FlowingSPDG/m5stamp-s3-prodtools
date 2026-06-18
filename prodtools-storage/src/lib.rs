#![no_std]

use heapless::String;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct WifiConfig {
    pub ssid: String<32>,
    pub password: String<64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VmixEndpoint {
    pub octets: [u8; 4],
    pub port: u16,
}

impl VmixEndpoint {
    pub fn new(octets: [u8; 4], port: u16) -> Self {
        Self { octets, port }
    }

    pub fn display(&self) -> String<16> {
        let mut s = String::new();
        let _ = core::fmt::write(
            &mut s,
            format_args!(
                "{}.{}.{}.{}",
                self.octets[0],
                self.octets[1],
                self.octets[2],
                self.octets[3]
            ),
        );
        s
    }
}

impl Default for VmixEndpoint {
    fn default() -> Self {
        Self {
            octets: [192, 168, 1, 100],
            port: 8099,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AppSettings {
    pub wifi: WifiConfig,
    pub vmix: VmixEndpoint,
    pub atem: VmixEndpoint,
}

impl AppSettings {
    pub const fn default_atem() -> Self {
        Self {
            wifi: WifiConfig {
                ssid: String::new(),
                password: String::new(),
            },
            vmix: VmixEndpoint {
                octets: [192, 168, 1, 100],
                port: 8099,
            },
            atem: VmixEndpoint {
                octets: [192, 168, 1, 101],
                port: 9910,
            },
        }
    }
}

#[cfg(feature = "esp")]
pub mod nvs {
    use super::AppSettings;
    use embedded_storage::{ReadStorage, Storage};
    use esp_storage::FlashStorage;

    const NVS_OFFSET: u32 = 0x9000;
    const MAGIC: u32 = 0x5052_4F44;

    pub fn load(settings: &mut AppSettings) -> bool {
        let mut flash = FlashStorage::new();
        let mut header = [0u8; 8];
        if flash.read(NVS_OFFSET, &mut header).is_err() {
            return false;
        }
        let magic = u32::from_le_bytes(header[0..4].try_into().unwrap());
        if magic != MAGIC {
            return false;
        }
        let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
        if len > 512 {
            return false;
        }
        let mut buf = [0u8; 512];
        if flash.read(NVS_OFFSET + 8, &mut buf[..len]).is_err() {
            return false;
        }
        if let Ok(decoded) = serde_json_core::from_slice::<AppSettings>(&buf[..len]) {
            *settings = decoded.0;
            true
        } else {
            false
        }
    }

    pub fn save(settings: &AppSettings) -> bool {
        let mut flash = FlashStorage::new();
        let Ok(encoded) = serde_json_core::to_string::<AppSettings, 512>(settings) else {
            return false;
        };
        let bytes = encoded.as_bytes();
        if bytes.len() > 504 {
            return false;
        }
        let mut header = [0u8; 8];
        header[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        header[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        if flash.write(NVS_OFFSET, &header).is_err() {
            return false;
        }
        flash.write(NVS_OFFSET + 8, bytes).is_ok()
    }
}

#[cfg(not(feature = "esp"))]
pub mod nvs {
    use super::AppSettings;

    pub fn load(_settings: &mut AppSettings) -> bool {
        false
    }

    pub fn save(_settings: &AppSettings) -> bool {
        false
    }
}
