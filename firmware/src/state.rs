use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicI8, AtomicU8, Ordering};

use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::blocking_mutex::Mutex;
use heapless::String;
use prodtools_shell::HeaderState;
use prodtools_storage::AppSettings;

pub static WIFI_LINK_UP: AtomicBool = AtomicBool::new(false);
pub static WIFI_RSSI: AtomicI8 = AtomicI8::new(-100);
pub static BATTERY_PERCENT: AtomicU8 = AtomicU8::new(0);
pub static TIME_HMS: Mutex<CriticalSectionRawMutex, RefCell<[u8; 3]>> =
    Mutex::new(RefCell::new([0, 0, 0]));

pub static SETTINGS: Mutex<CriticalSectionRawMutex, RefCell<AppSettings>> =
    Mutex::new(RefCell::new(AppSettings::default_atem()));

pub fn header_state() -> HeaderState {
    TIME_HMS.lock(|time| HeaderState {
        wifi_connected: WIFI_LINK_UP.load(Ordering::Relaxed),
        wifi_rssi: WIFI_RSSI.load(Ordering::Relaxed),
        battery_percent: BATTERY_PERCENT.load(Ordering::Relaxed),
        time_hms: *time.borrow(),
    })
}

pub fn set_time_hms(h: u8, m: u8, s: u8) {
    TIME_HMS.lock(|time| {
        *time.borrow_mut() = [h, m, s];
    });
}

pub fn with_settings<R>(f: impl FnOnce(&AppSettings) -> R) -> R {
    SETTINGS.lock(|settings| f(&settings.borrow()))
}

pub fn with_settings_mut<R>(f: impl FnOnce(&mut AppSettings) -> R) -> R {
    SETTINGS.lock(|settings| f(&mut settings.borrow_mut()))
}

pub struct VmixUiState {
    pub connected: bool,
    pub tally_line: String<128>,
    pub acts_line: String<64>,
}

impl Default for VmixUiState {
    fn default() -> Self {
        Self {
            connected: false,
            tally_line: String::new(),
            acts_line: String::new(),
        }
    }
}

pub static VMIX_UI: Mutex<CriticalSectionRawMutex, RefCell<VmixUiState>> = Mutex::new(RefCell::new(
    VmixUiState {
        connected: false,
        tally_line: String::new(),
        acts_line: String::new(),
    },
));

pub fn with_vmix_ui<R>(f: impl FnOnce(&VmixUiState) -> R) -> R {
    VMIX_UI.lock(|ui| f(&ui.borrow()))
}

pub fn with_vmix_ui_mut<R>(f: impl FnOnce(&mut VmixUiState) -> R) -> R {
    VMIX_UI.lock(|ui| f(&mut ui.borrow_mut()))
}

pub struct AtemUiState {
    pub connected: bool,
    pub me0_pgm: u16,
    pub me0_pvw: u16,
    pub stub: bool,
}

impl Default for AtemUiState {
    fn default() -> Self {
        Self {
            connected: false,
            me0_pgm: 0,
            me0_pvw: 0,
            stub: false,
        }
    }
}

pub static ATEM_UI: Mutex<CriticalSectionRawMutex, RefCell<AtemUiState>> = Mutex::new(RefCell::new(
    AtemUiState {
        connected: false,
        me0_pgm: 0,
        me0_pvw: 0,
        stub: false,
    },
));

pub fn with_atem_ui_mut<R>(f: impl FnOnce(&mut AtemUiState) -> R) -> R {
    ATEM_UI.lock(|ui| f(&mut ui.borrow_mut()))
}

pub static VMIX_STOP: AtomicBool = AtomicBool::new(false);
pub static ATEM_STOP: AtomicBool = AtomicBool::new(false);
pub static WIFI_RECONNECT: AtomicBool = AtomicBool::new(false);

pub static VMIX_CMD: Mutex<CriticalSectionRawMutex, RefCell<Option<edge_studiocoast_vmix::VmixCommand>>> =
    Mutex::new(RefCell::new(None));

pub fn take_vmix_cmd() -> Option<edge_studiocoast_vmix::VmixCommand> {
    VMIX_CMD.lock(|cmd| cmd.borrow_mut().take())
}

pub fn set_vmix_cmd(cmd: edge_studiocoast_vmix::VmixCommand) {
    VMIX_CMD.lock(|slot| {
        *slot.borrow_mut() = Some(cmd);
    });
}
