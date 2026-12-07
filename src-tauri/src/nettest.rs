use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::net::{TcpStream, UdpSocket};

use crate::config::Gate;

const PROBE_ROUNDS: usize = 30;
const PROBE_EVERY: Duration = Duration::from_secs(1);
const TCP_TIMEOUT: Duration = Duration::from_secs(2);
const UDP_TIMEOUT: Duration = Duration::from_millis(900);
const UDP_QUERY_TEXT: &[u8] = b"\xff\xff\xff\xffgetinfo lumoralauncher";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetResult {
    pub gate: String,
    pub host: String,
    pub ok: bool,
    pub sent: usize,
    pub recv: usize,
    pub loss: f64,
    pub min: f64,
    pub avg: f64,
    pub max: f64,
    pub jitter: f64,
    pub rating: String,
    pub level: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetProgress {
    pub gate: String,
    pub i: usize,
    pub n: usize,
    pub ms: f64,
    pub udp_lost: bool,
    pub avg: f64,
    pub min: f64,
    pub max: f64,
    pub jitter: f64,
    pub loss: f64,
    pub ok: usize,
}

fn rate(avg: f64, loss: f64, recv: usize) -> (&'static str, u8) {
    if recv == 0 {
        ("Unreachable", 0)
    } else if loss > 15.0 || avg >= 150.0 {
        ("Poor", 0)
    } else if loss > 6.0 || avg >= 80.0 {
        ("Fair", 1)
    } else if loss > 2.0 || avg >= 30.0 {
        ("Good", 2)
    } else {
        ("Excellent", 3)
    }
}

async fn udp_probe(addr: &str) -> f64 {
    let sock = match UdpSocket::bind("0.0.0.0:0").await {
        Ok(s) => s,
        Err(_) => return -1.0,
    };
    if sock.connect(addr).await.is_err() {
        return -1.0;
    }
    let start = Instant::now();
    if tokio::time::timeout(UDP_TIMEOUT, sock.send(UDP_QUERY_TEXT))
        .await
        .ok()
        .and_then(|r| r.ok())
        .is_none()
    {
        return -1.0;
    }
    let mut buf = [0u8; 2048];
    match tokio::time::timeout(UDP_TIMEOUT, sock.recv(&mut buf)).await {
        Ok(Ok(_)) => start.elapsed().as_micros() as f64 / 1000.0,
        _ => -1.0,
    }
}

#[derive(Default)]
struct Stats {
    rtts: Vec<f64>,
    udp_sent: usize,
    udp_ok: usize,
    tcp_sent: usize,
    tcp_ok: usize,
    min: f64,
    max: f64,
    total: f64,
    jsum: f64,
}

impl Stats {
    fn add_tcp(&mut self, ms: f64) {
        self.tcp_sent += 1;
        if ms < 0.0 {
            return;
        }
        if self.tcp_ok == 0 {
            self.min = ms;
            self.max = ms;
        } else if let Some(&prev) = self.rtts.last() {
            self.jsum += (ms - prev).abs();
            self.min = self.min.min(ms);
            self.max = self.max.max(ms);
        }
        self.rtts.push(ms);
        self.tcp_ok += 1;
        self.total += ms;
    }

    fn avg(&self) -> f64 {
        if self.tcp_ok == 0 {
            0.0
        } else {
            self.total / self.tcp_ok as f64
        }
    }

    fn jitter(&self) -> f64 {
        if self.tcp_ok < 2 {
            0.0
        } else {
            self.jsum / (self.tcp_ok - 1) as f64
        }
    }

    fn loss(&self) -> f64 {
        if self.udp_ok > 0 && self.udp_sent > 0 {
            (self.udp_sent - self.udp_ok) as f64 / self.udp_sent as f64 * 100.0
        } else if self.tcp_sent > 0 {
            (self.tcp_sent - self.tcp_ok) as f64 / self.tcp_sent as f64 * 100.0
        } else {
            0.0
        }
    }
}

pub async fn run_gate_test(app: &AppHandle, gate: Gate) -> NetResult {
    let addr = format!("{}:{}", gate.host, gate.port);
    let mut stats = Stats::default();
    let mut first_err: Option<String> = None;

    for i in 0..PROBE_ROUNDS {
        let round = Instant::now();
        let tcp_ms = match tokio::time::timeout(TCP_TIMEOUT, TcpStream::connect(&addr)).await {
            Ok(Ok(_stream)) => round.elapsed().as_micros() as f64 / 1000.0,
            Ok(Err(e)) => {
                if first_err.is_none() {
                    first_err = Some(e.to_string());
                }
                -1.0
            }
            Err(_) => {
                if first_err.is_none() {
                    first_err = Some("timeout".into());
                }
                -1.0
            }
        };
        stats.add_tcp(tcp_ms);

        let udp_ms = udp_probe(&addr).await;
        stats.udp_sent += 1;
        if udp_ms >= 0.0 {
            stats.udp_ok += 1;
        }

        let _ = app.emit(
            "net:progress",
            NetProgress {
                gate: gate.id.clone(),
                i: i + 1,
                n: PROBE_ROUNDS,
                ms: tcp_ms,
                udp_lost: udp_ms < 0.0,
                avg: stats.avg(),
                min: stats.min,
                max: stats.max,
                jitter: stats.jitter(),
                loss: stats.loss(),
                ok: stats.tcp_ok,
            },
        );

        if i + 1 < PROBE_ROUNDS {
            let elapsed = round.elapsed();
            if elapsed < PROBE_EVERY {
                tokio::time::sleep(PROBE_EVERY - elapsed).await;
            }
        }
    }

    let loss = stats.loss();
    let avg = stats.avg();
    let (rating, level) = rate(avg, loss, stats.tcp_ok);

    NetResult {
        gate: gate.id,
        host: gate.host,
        ok: stats.tcp_ok > 0,
        sent: PROBE_ROUNDS,
        recv: stats.tcp_ok,
        loss,
        min: if stats.tcp_ok > 0 { stats.min } else { 0.0 },
        avg: if stats.tcp_ok > 0 { avg } else { 0.0 },
        max: if stats.tcp_ok > 0 { stats.max } else { 0.0 },
        jitter: if stats.tcp_ok > 0 { stats.jitter() } else { 0.0 },
        rating: rating.into(),
        level,
        error: if stats.tcp_ok > 0 { None } else { first_err },
    }
}
