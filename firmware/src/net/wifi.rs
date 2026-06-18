use core::sync::atomic::Ordering;

use alloc::string::ToString;

use embassy_executor::Spawner;
use embassy_net::{Runner, Stack, StackResources};
use embassy_time::{Duration, Timer};
use esp_hal::rng::Rng;
use esp_println::println;
use esp_radio::wifi::{
    self, Config, ControllerConfig, Interface, WifiController, sta::StationConfig,
};
use static_cell::StaticCell;

use crate::state::{with_settings, with_settings_mut, WIFI_LINK_UP, WIFI_RECONNECT, WIFI_RSSI};

macro_rules! mk_static {
    ($t:ty, $val:expr) => {{
        static STATIC_CELL: StaticCell<$t> = StaticCell::new();
        STATIC_CELL.init($val)
    }};
}

static STACK: StaticCell<Stack<'static>> = StaticCell::new();

pub fn init_wifi(
    spawner: Spawner,
    wifi_periph: esp_hal::peripherals::WIFI<'static>,
) -> &'static Stack<'static> {
    let (ssid, password) = with_settings(|settings| {
        (settings.wifi.ssid.clone(), settings.wifi.password.clone())
    });

    let station_config = if ssid.is_empty() {
        Config::Station(StationConfig::default())
    } else {
        Config::Station(
            StationConfig::default()
                .with_ssid(ssid.as_str())
                .with_password(password.to_string()),
        )
    };

    let (controller, interfaces) = wifi::new(
        wifi_periph,
        ControllerConfig::default().with_initial_config(station_config),
    )
    .expect("wifi init");

    let config = embassy_net::Config::dhcpv4(Default::default());
    let rng = Rng::new();
    let seed = (rng.random() as u64) << 32 | rng.random() as u64;

    let (stack, runner) = embassy_net::new(
        interfaces.station,
        config,
        mk_static!(StackResources<3>, StackResources::<3>::new()),
        seed,
    );

    spawner.spawn(connection(controller).unwrap());
    spawner.spawn(net_task(runner).unwrap());

    STACK.init(stack)
}

#[embassy_executor::task]
async fn connection(mut controller: WifiController<'static>) {
    loop {
        if WIFI_RECONNECT.swap(false, Ordering::Relaxed) {
            with_settings_mut(|settings| {
                if !settings.wifi.ssid.is_empty() {
                    let cfg = Config::Station(
                        StationConfig::default()
                            .with_ssid(settings.wifi.ssid.as_str())
                            .with_password(settings.wifi.password.to_string()),
                    );
                    let _ = controller.set_config(&cfg);
                }
            });
        }

        match controller.connect_async().await {
            Ok(info) => {
                println!("WiFi connected: {:?}", info);
                WIFI_LINK_UP.store(true, Ordering::Relaxed);
                if let Ok(rssi) = controller.rssi() {
                    WIFI_RSSI.store(rssi as i8, Ordering::Relaxed);
                }
                let _ = controller.wait_for_disconnect_async().await;
                WIFI_LINK_UP.store(false, Ordering::Relaxed);
            }
            Err(e) => {
                println!("WiFi connect err: {:?}", e);
                WIFI_LINK_UP.store(false, Ordering::Relaxed);
            }
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

#[embassy_executor::task]
async fn net_task(mut runner: Runner<'static, Interface<'static>>) {
    runner.run().await
}

pub async fn wait_for_ip(stack: &Stack<'static>) {
    loop {
        if stack.is_link_up() {
            if stack.config_v4().is_some() {
                break;
            }
        }
        Timer::after(Duration::from_millis(200)).await;
    }
}
