use core::fmt;
use core::net::SocketAddr;
use core::sync::atomic::{AtomicBool, Ordering};

use edge_bmd_atem::io::{ErrorType, UdpReceive, UdpReceiveBounded, UdpSend};
use edge_bmd_atem::{parse_atoms, AtemPacketPayload, AtemSession, SessionConfig, ATEM_UDP_PORT};
use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_net::{
    udp::{PacketMetadata, UdpMetadata, UdpSocket},
    IpAddress, Stack,
};
use embassy_time::{Duration, Instant, Timer};
use embedded_io_async::ErrorKind;
use esp_println::println;

use crate::state::{with_atem_ui_mut, with_settings, ATEM_STOP};

static ATEM_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn atem_enter() {
    ATEM_ACTIVE.store(true, Ordering::Relaxed);
}

pub fn atem_exit() {
    ATEM_ACTIVE.store(false, Ordering::Relaxed);
    ATEM_STOP.store(true, Ordering::Relaxed);
}

pub fn spawn_atem(spawner: Spawner, stack: &'static Stack<'static>) {
    spawner.spawn(atem_connection(stack).unwrap());
}

#[derive(Debug)]
enum AtemUdpError {
    Send(embassy_net::udp::SendError),
    Recv(embassy_net::udp::RecvError),
}

impl fmt::Display for AtemUdpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl core::error::Error for AtemUdpError {}

impl embedded_io_async::Error for AtemUdpError {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Other
    }
}

fn meta_to_addr(meta: UdpMetadata) -> SocketAddr {
    let ip = match meta.endpoint.addr {
        IpAddress::Ipv4(v4) => core::net::IpAddr::V4(v4),
        #[allow(unreachable_patterns)]
        _ => core::net::IpAddr::V4(core::net::Ipv4Addr::UNSPECIFIED),
    };
    SocketAddr::from((ip, meta.endpoint.port))
}

struct EmbassyUdp<'s> {
    socket: UdpSocket<'s>,
}

impl ErrorType for EmbassyUdp<'_> {
    type Error = AtemUdpError;
}

impl UdpReceive for EmbassyUdp<'_> {
    async fn receive(&mut self, buffer: &mut [u8]) -> Result<(usize, SocketAddr), Self::Error> {
        self.socket
            .recv_from(buffer)
            .await
            .map(|(n, meta)| (n, meta_to_addr(meta)))
            .map_err(AtemUdpError::Recv)
    }
}

impl UdpSend for EmbassyUdp<'_> {
    async fn send(&mut self, remote: SocketAddr, data: &[u8]) -> Result<(), Self::Error> {
        let SocketAddr::V4(v4) = remote else {
            return Err(AtemUdpError::Send(embassy_net::udp::SendError::NoRoute));
        };
        self.socket
            .send_to(data, v4)
            .await
            .map_err(AtemUdpError::Send)
    }
}

impl UdpReceiveBounded for EmbassyUdp<'_> {
    async fn receive_for(
        &mut self,
        buffer: &mut [u8],
        timeout_ms: u32,
    ) -> Result<Option<(usize, SocketAddr)>, Self::Error> {
        match select(
            self.socket.recv_from(buffer),
            Timer::after(Duration::from_millis(timeout_ms as u64)),
        )
        .await
        {
            Either::First(Ok((n, meta))) => Ok(Some((n, meta_to_addr(meta)))),
            Either::First(Err(e)) => Err(AtemUdpError::Recv(e)),
            Either::Second(_) => Ok(None),
        }
    }
}

#[embassy_executor::task]
async fn atem_connection(stack: &'static Stack<'static>) {
    loop {
        while !ATEM_ACTIVE.load(Ordering::Relaxed) {
            Timer::after(Duration::from_millis(100)).await;
        }
        ATEM_STOP.store(false, Ordering::Relaxed);

        let endpoint = with_settings(|s| s.atem);
        let remote = SocketAddr::from((
            core::net::Ipv4Addr::new(
                endpoint.octets[0],
                endpoint.octets[1],
                endpoint.octets[2],
                endpoint.octets[3],
            ),
            if endpoint.port == 0 {
                ATEM_UDP_PORT
            } else {
                endpoint.port
            },
        ));

        let mut rx_meta = [PacketMetadata::EMPTY; 4];
        let mut rx_buf = [0u8; 2048];
        let mut tx_meta = [PacketMetadata::EMPTY; 4];
        let mut tx_buf = [0u8; 512];

        let mut socket = UdpSocket::new(*stack, &mut rx_meta, &mut rx_buf, &mut tx_meta, &mut tx_buf);
        if socket.bind(0).is_err() {
            set_atem_stub(true);
            continue;
        }

        let mut udp = EmbassyUdp { socket };
        let start = Instant::now();
        let mut now_ms = || start.elapsed().as_millis() as u32;

        let session = match AtemSession::connect(
            &mut udp,
            remote,
            0x2970,
            SessionConfig::default(),
            &mut now_ms,
        )
        .await
        {
            Ok(s) => s,
            Err(e) => {
                println!("ATEM connect failed: {:?}", e);
                set_atem_stub(true);
                while ATEM_ACTIVE.load(Ordering::Relaxed) {
                    Timer::after(Duration::from_millis(200)).await;
                }
                continue;
            }
        };

        set_atem_stub(false);
        with_atem_ui_mut(|ui| {
            ui.connected = true;
        });

        let mut rx = [0u8; 2048];
        loop {
            if !ATEM_ACTIVE.load(Ordering::Relaxed) || ATEM_STOP.load(Ordering::Relaxed) {
                break;
            }
            match udp.receive_for(&mut rx, 200).await {
                Ok(Some((n, _))) => parse_atem_datagram(&rx[..n]),
                Ok(None) => {}
                Err(_) => break,
            }
        }

        with_atem_ui_mut(|ui| {
            ui.connected = false;
        });
        let _ = session;
    }
}

fn set_atem_stub(stub: bool) {
    with_atem_ui_mut(|ui| {
        ui.stub = stub;
    });
}

fn parse_atem_datagram(data: &[u8]) {
    if let Ok(pkt) = edge_bmd_atem::AtemPacket::decode(data) {
        if let AtemPacketPayload::Atoms(atoms) = pkt.payload {
            if let Ok(parsed) = parse_atoms(&atoms) {
                for atom in parsed {
                    match atom.name.0 {
                        name if name == *b"CPgI" && atom.data.len() >= 4 => {
                            let src =
                                u16::from_le_bytes(atom.data[2..4].try_into().unwrap_or([0, 0]));
                            with_atem_ui_mut(|ui| {
                                ui.me0_pgm = src;
                            });
                        }
                        name if name == *b"CPvI" && atom.data.len() >= 4 => {
                            let src =
                                u16::from_le_bytes(atom.data[2..4].try_into().unwrap_or([0, 0]));
                            with_atem_ui_mut(|ui| {
                                ui.me0_pvw = src;
                            });
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
