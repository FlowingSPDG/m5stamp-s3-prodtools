use core::net::{IpAddr, SocketAddr};

use embassy_executor::Spawner;
use embassy_net::{
    dns::DnsQueryType,
    udp::{PacketMetadata, UdpSocket},
    Stack,
};
use embassy_time::{Duration, Instant, Timer};
use esp_hal::rtc_cntl::Rtc;
use esp_println::println;
use sntpc::{get_time, NtpContext, NtpTimestampGenerator};
use sntpc_net_embassy::UdpSocketWrapper;

use crate::state::set_time_hms;

const NTP_SERVER: &str = "pool.ntp.org";

#[derive(Clone, Copy)]
struct BootTimestamp {
    instant: Instant,
}

impl Default for BootTimestamp {
    fn default() -> Self {
        Self {
            instant: Instant::MIN,
        }
    }
}

impl NtpTimestampGenerator for BootTimestamp {
    fn init(&mut self) {
        self.instant = Instant::now();
    }

    fn timestamp_sec(&self) -> u64 {
        self.instant.as_secs()
    }

    fn timestamp_subsec_micros(&self) -> u32 {
        (self.instant.as_micros() % 1_000_000) as u32
    }
}

pub fn spawn_ntp(spawner: Spawner, stack: &'static Stack<'static>, rtc: &'static Rtc<'static>) {
    spawner.spawn(ntp_task(stack, rtc).unwrap());
}

#[embassy_executor::task]
async fn ntp_task(stack: &'static Stack<'static>, rtc: &'static Rtc<'static>) {
    let mut rx_meta = [PacketMetadata::EMPTY; 4];
    let mut rx_buffer = [0u8; 512];
    let mut tx_meta = [PacketMetadata::EMPTY; 4];
    let mut tx_buffer = [0u8; 256];

    loop {
        if !stack.is_link_up() {
            Timer::after(Duration::from_secs(5)).await;
            continue;
        }

        let addrs = match stack.dns_query(NTP_SERVER, DnsQueryType::A).await {
            Ok(a) => a,
            Err(_) => {
                Timer::after(Duration::from_secs(30)).await;
                continue;
            }
        };
        if addrs.is_empty() {
            Timer::after(Duration::from_secs(30)).await;
            continue;
        }

        let mut socket = UdpSocket::new(
            *stack,
            &mut rx_meta,
            &mut rx_buffer,
            &mut tx_meta,
            &mut tx_buffer,
        );
        if socket.bind(123).is_err() {
            Timer::after(Duration::from_secs(30)).await;
            continue;
        }

        let wrapper = UdpSocketWrapper::new(socket);
        let addr: IpAddr = addrs[0].into();
        match get_time(
            SocketAddr::from((addr, 123)),
            &wrapper,
            NtpContext::new(BootTimestamp::default()),
        )
        .await
        {
            Ok(time) => {
                rtc.set_current_time_us(
                    time.sec() as u64 * 1_000_000
                        + ((time.sec_fraction() as u64 * 1_000_000) >> 32),
                );
                let total = time.sec();
                let h = ((total / 3600) % 24) as u8;
                let m = ((total / 60) % 60) as u8;
                let s = (total % 60) as u8;
                set_time_hms(h, m, s);
                println!("NTP sync OK {h:02}:{m:02}:{s:02}");
            }
            Err(e) => println!("NTP err: {:?}", e),
        }

        Timer::after(Duration::from_secs(300)).await;
    }
}
