//! Prints the aircraft's attitude for ten seconds.
//!
//! Needs an aircraft connected through a serial port, and the credentials of
//! an app from the DJI developer site:
//!
//! ```sh
//! DJI_APP_NAME=... DJI_APP_ID=... DJI_APP_KEY=... DJI_APP_LICENSE=... \
//! DJI_DEVELOPER_ACCOUNT=... cargo run --example telemetry -- <port> <baud rate>
//! ```

use std::error::Error;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use dji_psdk::platform::{Platform, linux::LinuxUart};
use dji_psdk::{AppInfo, Psdk};
use dji_psdk_telemetry::{Frequency, Telemetry, topic};

fn env(name: &str) -> Result<String, Box<dyn Error>> {
    std::env::var(name).map_err(|e| format!("{name}: {e}").into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(port), Some(baud_rate)) = (args.next(), args.next()) else {
        return Err("usage: telemetry <port> <baud rate>".into());
    };

    let app = AppInfo {
        name: env("DJI_APP_NAME")?,
        id: env("DJI_APP_ID")?,
        key: env("DJI_APP_KEY")?,
        license: env("DJI_APP_LICENSE")?,
        developer_account: env("DJI_DEVELOPER_ACCOUNT")?,
        baud_rate: baud_rate.parse()?,
    };
    let psdk = Psdk::builder(Platform::new(LinuxUart::new(port)), app)
        .init()?
        .start()?;

    let telemetry = Telemetry::open(psdk.fc_subscription)?;
    // Callbacks run on PSDK's thread and must not block it, so the values go
    // to the main thread.
    let (tx, rx) = mpsc::channel();
    telemetry.subscribe_with::<topic::Quaternion>(Frequency::Hz10, move |q, timestamp| {
        let _ = tx.send(([q.q0, q.q1, q.q2, q.q3], timestamp.millisecond));
    })?;

    let deadline = Instant::now() + Duration::from_secs(10);
    while let Ok((q, ms)) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        println!(
            "{ms:>10} ms  w {:+.3}  x {:+.3}  y {:+.3}  z {:+.3}",
            q[0], q[1], q[2], q[3]
        );
    }
    Ok(())
}
