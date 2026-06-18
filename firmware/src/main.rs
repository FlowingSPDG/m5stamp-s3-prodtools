#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

extern crate alloc;

mod apps;
mod net;
mod state;

use cardputer_adv_keyboard::KeyInput;
use embassy_executor::Spawner;
use embassy_time::{Duration, Instant, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::interrupt::software::SoftwareInterruptControl;
use esp_hal::rng::Rng;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;
use prodtools_shell::{
    draw_atem_app, draw_menu, draw_settings_app, draw_splash, draw_timer_app, draw_vmix_app,
    AppId, Navigator, Screen,
};
use prodtools_storage::nvs;

use apps::{atem::AtemApp, settings::SettingsApp, timer::TimerApp, vmix::VmixApp};
use board::{
    init_display_pins, BatteryMonitor, DisplayRef, HomeButton, KeyboardDriver, HOME_SIGNAL,
};
use state::{header_state, with_settings_mut, BATTERY_PERCENT};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    esp_println::logger::init_logger_from_env();
    esp_alloc::heap_allocator!(size: 72 * 1024);

    {
        with_settings_mut(|settings| {
            if !nvs::load(settings) {
                println!("Using default settings");
            }
        });
    }

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let sw_int = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_int.software_interrupt0);

    let (mut display, _bl) = init_display_pins(
        peripherals.SPI2,
        peripherals.GPIO36,
        peripherals.GPIO35,
        peripherals.GPIO34,
        peripherals.GPIO37,
        peripherals.GPIO33,
        peripherals.GPIO38,
    )
    .expect("display init");

    let i2c = I2c::new(
        peripherals.I2C0,
        I2cConfig::default().with_frequency(esp_hal::time::Rate::from_khz(400)),
    )
    .unwrap()
    .with_sda(peripherals.GPIO8)
    .with_scl(peripherals.GPIO9);

    let mut keyboard = KeyboardDriver::new(i2c).expect("keyboard");
    let mut home = HomeButton::new(peripherals.GPIO0, 500);
    let mut battery = BatteryMonitor::new(peripherals.ADC1, peripherals.GPIO10);

    static RTC: static_cell::StaticCell<esp_hal::rtc_cntl::Rtc<'static>> =
        static_cell::StaticCell::new();
    let rtc = RTC.init(esp_hal::rtc_cntl::Rtc::new(peripherals.LPWR));

    let stack = net::wifi::init_wifi(spawner, peripherals.WIFI);

    net::vmix_task::spawn_vmix(spawner, stack);
    net::atem_task::spawn_atem(spawner, stack);
    net::ntp::spawn_ntp(spawner, stack, rtc);

    let mut navigator = Navigator::new();
    let mut timer_app = TimerApp::new();
    let mut settings_app = SettingsApp::new();
    let mut last_draw = Instant::now();
    let mut last_status = Instant::now();
    let display_ref = DisplayRef::new(core::cell::RefCell::new(&mut display));

    loop {
        let now_ms = Instant::now().as_millis() as u64;
        home.tick(now_ms);

        let key_char = poll_char(&mut keyboard);
        let key_input = poll_input(&mut keyboard);

        if navigator.screen == Screen::Splash {
            display_ref.with(|d| draw_splash(d));
            if key_char.is_some() || key_input.is_some() {
                navigator.leave_splash();
            }
        } else if home_pressed() {
            match navigator.screen {
                Screen::Vmix => VmixApp::on_exit(),
                Screen::Atem => AtemApp::on_exit(),
                _ => {}
            }
            navigator.go_home();
        } else {
            match navigator.screen {
                Screen::Menu => {
                    if let Some(c) = key_char {
                        if let Some(app) = AppId::from_digit(c) {
                            navigator.open_app(app);
                            match app {
                                AppId::Vmix => VmixApp::on_enter(),
                                AppId::Atem => AtemApp::on_enter(),
                                _ => {}
                            }
                        }
                    }
                    if last_draw.elapsed() > Duration::from_millis(250) {
                        display_ref.with(|d| draw_menu(d, &header_state()));
                        last_draw = Instant::now();
                    }
                }
                Screen::Timer => {
                    timer_app.tick(key_char).await;
                    if last_draw.elapsed() > Duration::from_millis(100) {
                        display_ref.with(|d| {
                            draw_timer_app(
                                d,
                                &header_state(),
                                timer_app.elapsed_display().as_str(),
                                timer_app.is_running(),
                            )
                        });
                        last_draw = Instant::now();
                    }
                }
                Screen::Vmix => {
                    VmixApp::tick(key_char).await;
                    if last_draw.elapsed() > Duration::from_millis(100) {
                        let (ip, connected, tally, acts) = VmixApp::ui_snapshot();
                        display_ref.with(|d| {
                            draw_vmix_app(
                                d,
                                &header_state(),
                                ip.as_str(),
                                connected,
                                tally.as_str(),
                                acts.as_str(),
                            )
                        });
                        last_draw = Instant::now();
                    }
                }
                Screen::Atem => {
                    AtemApp::tick(key_char).await;
                    if last_draw.elapsed() > Duration::from_millis(100) {
                        let (ip, connected, stub, pgm, pvw) = AtemApp::ui_snapshot();
                        let line0 = format_me_line("ME0 PGM", pgm);
                        let line1 = format_me_line("ME0 PVW", pvw);
                        display_ref.with(|d| {
                            draw_atem_app(
                                d,
                                &header_state(),
                                ip.as_str(),
                                connected,
                                &[line0.as_str(), line1.as_str()],
                                stub,
                            )
                        });
                        last_draw = Instant::now();
                    }
                }
                Screen::Settings => {
                    settings_app.tick(key_input).await;
                    if last_draw.elapsed() > Duration::from_millis(100) {
                        display_ref.with(|d| {
                            draw_settings_app(
                                d,
                                &header_state(),
                                settings_app.ssid(),
                                settings_app.editing_password(),
                                settings_app.cursor_line().as_str(),
                            )
                        });
                        last_draw = Instant::now();
                    }
                }
                Screen::Splash => {}
            }
        }

        if last_status.elapsed() > Duration::from_secs(1) {
            BATTERY_PERCENT.store(battery.percent(), core::sync::atomic::Ordering::Relaxed);
            last_status = Instant::now();
        }

        Timer::after(Duration::from_millis(16)).await;
    }
}

fn format_me_line(label: &str, src: u16) -> heapless::String<24> {
    let mut s = heapless::String::new();
    let _ = core::fmt::write(&mut s, format_args!("{label}: {src}"));
    s
}

fn home_pressed() -> bool {
    HOME_SIGNAL.signaled()
}

fn poll_char(keyboard: &mut KeyboardDriver<impl embedded_hal::i2c::I2c>) -> Option<char> {
    keyboard.poll_inputs().ok().and_then(|inputs| {
        inputs.into_iter().find_map(|input| match input {
            KeyInput::Char(c) => Some(c),
            _ => None,
        })
    })
}

fn poll_input(
    keyboard: &mut KeyboardDriver<impl embedded_hal::i2c::I2c>,
) -> Option<KeyInput> {
    keyboard.poll_inputs().ok().and_then(|mut inputs| inputs.pop())
}
