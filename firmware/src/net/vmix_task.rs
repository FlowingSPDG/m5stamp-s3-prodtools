use core::sync::atomic::{AtomicBool, Ordering};

use edge_studiocoast_vmix::{
    encode, parse_activators_data, parse_line, ActivatorsData, LineBuffer, ResponseStatus,
    TallyResponse, VmixCommand, VmixResponse, VMIX_TCP_PORT,
};
use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_net::Stack;
use embassy_time::{Duration, Timer, WithTimeout};
use embedded_io::ReadReady;
use embedded_io_async::Write;
use esp_println::println;

use crate::state::{take_vmix_cmd, with_settings, with_vmix_ui_mut, set_vmix_cmd};

static VMIX_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn vmix_enter() {
    VMIX_ACTIVE.store(true, Ordering::Relaxed);
}

pub fn vmix_exit() {
    VMIX_ACTIVE.store(false, Ordering::Relaxed);
}

pub fn spawn_vmix(spawner: Spawner, stack: &'static Stack<'static>) {
    spawner.spawn(vmix_connection(stack).unwrap());
}

#[embassy_executor::task]
async fn vmix_connection(stack: &'static Stack<'static>) {
    loop {
        while !VMIX_ACTIVE.load(Ordering::Relaxed) {
            Timer::after(Duration::from_millis(100)).await;
        }

        let endpoint = with_settings(|s| s.vmix);

        let ip = core::net::Ipv4Addr::new(
            endpoint.octets[0],
            endpoint.octets[1],
            endpoint.octets[2],
            endpoint.octets[3],
        );

        static mut RX_BUF: [u8; 2048] = [0; 2048];
        static mut TX_BUF: [u8; 2048] = [0; 2048];
        #[allow(static_mut_refs)]
        let rx_buffer = unsafe { &mut RX_BUF };
        #[allow(static_mut_refs)]
        let tx_buffer = unsafe { &mut TX_BUF };

        let mut socket = embassy_net::tcp::TcpSocket::new(*stack, rx_buffer, tx_buffer);
        let port = if endpoint.port == 0 {
            VMIX_TCP_PORT
        } else {
            endpoint.port
        };

        with_vmix_ui_mut(|ui| {
            ui.connected = false;
        });

        match socket
            .connect((ip, port))
            .with_timeout(Duration::from_secs(8))
            .await
        {
            Ok(Ok(())) => {}
            _ => {
                println!("vMix connect failed");
                if !VMIX_ACTIVE.load(Ordering::Relaxed) {
                    continue;
                }
                Timer::after(Duration::from_secs(2)).await;
                continue;
            }
        }

        with_vmix_ui_mut(|ui| {
            ui.connected = true;
        });

        let (mut reader, mut writer) = socket.split();
        let _ = writer.write(b"SUBSCRIBE TALLY\r\n").await;
        let _ = writer.write(b"SUBSCRIBE ACTS\r\n").await;

        let mut line_buffer = LineBuffer::new(1024);

        loop {
            if !VMIX_ACTIVE.load(Ordering::Relaxed) {
                break;
            }

            if let Some(cmd) = take_vmix_cmd() {
                let bytes = encode(&cmd);
                let _ = writer.write(bytes.as_slice()).await;
            }

            let poll = async {
                if reader.read_ready().unwrap_or(false) {
                    let mut buf = [0u8; 512];
                    match reader.read(&mut buf).await {
                        Ok(0) => return false,
                        Ok(n) => {
                            if line_buffer.push_chunk(&buf[..n]).is_err() {
                                return false;
                            }
                            while let Some(line) = line_buffer.pop_line() {
                                dispatch_line(&line);
                            }
                        }
                        Err(_) => return false,
                    }
                }
                true
            };

            match select(poll, Timer::after(Duration::from_millis(50))).await {
                Either::First(false) => break,
                Either::First(true) | Either::Second(_) => {}
            }
        }

        with_vmix_ui_mut(|ui| {
            ui.connected = false;
        });
    }
}

fn dispatch_line(line: &str) {
    match parse_line(line) {
        Ok(VmixResponse::Tally(ResponseStatus::Ok(tally))) => update_tally(&tally),
        Ok(VmixResponse::Acts(ResponseStatus::Ok(acts))) => {
            let typed = parse_activators_data(&acts);
            update_acts(&typed);
        }
        Ok(VmixResponse::Acts(ResponseStatus::ErDetail(d))) => {
            with_vmix_ui_mut(|ui| {
                ui.acts_line.clear();
                let _ = ui.acts_line.push_str("ACTS ER ");
                let _ = ui.acts_line.push_str(d.as_str());
            });
        }
        Err(edge_studiocoast_vmix::Error::XmlMultiLine { .. }) => {}
        _ => {}
    }
}

fn update_tally(tally: &TallyResponse) {
    with_vmix_ui_mut(|ui| {
        ui.tally_line.clear();
        for (i, state) in tally.states.iter().enumerate().take(32) {
            let ch = match state {
                edge_studiocoast_vmix::TallyState::Off => '0',
                edge_studiocoast_vmix::TallyState::Program => '1',
                edge_studiocoast_vmix::TallyState::Preview => '2',
                edge_studiocoast_vmix::TallyState::Unknown => '?',
            };
            if ch != '0' {
                let _ = core::fmt::write(&mut ui.tally_line, format_args!("{}:{ch} ", i + 1));
            }
        }
        if ui.tally_line.is_empty() {
            let _ = ui.tally_line.push_str("Tally idle");
        }
    });
}

fn update_acts(acts: &ActivatorsData) {
    with_vmix_ui_mut(|ui| {
        ui.acts_line.clear();
        let _ = ui.acts_line.push_str(acts.event_name());
        if let Some(n) = acts.input_number() {
            let _ = core::fmt::write(&mut ui.acts_line, format_args!(" #{n}"));
        }
        if let Some(v) = acts.bool_value() {
            let _ = core::fmt::write(&mut ui.acts_line, format_args!("={}", v as u8));
        }
    });
}

pub fn start_vmix_session() {
    VMIX_ACTIVE.store(false, Ordering::Relaxed);
    VMIX_ACTIVE.store(true, Ordering::Relaxed);
}

pub fn queue_vmix_command(cmd: VmixCommand) {
    set_vmix_cmd(cmd);
}
