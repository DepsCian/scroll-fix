use std::io::ErrorKind;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

mod core;
mod sys;

use core::filter::Filt;
use sys::{dev::Dev, sig, virt};

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: scroll-fix <event-path>");
        std::process::exit(2);
    });

    let flag = sig::init()?;
    let mut dev = Dev::open(&path)?;
    let mut virt = virt::mk(dev.inner())?;

    dev.grab()?;

    let mut filt = Filt::new(Duration::from_millis(60));
    let mut buf = Vec::with_capacity(8);

    loop {
        if flag.load(Relaxed) {
            break;
        }

        let evs = match dev.fetch_events() {
            Ok(it) => it,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };

        for ev in evs {
            match ev.destructure() {
                evdev::EventSummary::Synchronization(_, _, _) => {
                    if !buf.is_empty() {
                        virt.emit(&buf)?;
                        buf.clear();
                    }
                    continue;
                }
                evdev::EventSummary::RelativeAxis(_, evdev::RelativeAxisCode::REL_WHEEL, v)
                | evdev::EventSummary::RelativeAxis(_, evdev::RelativeAxisCode::REL_WHEEL_HI_RES, v) => {
                    if !filt.check(v) {
                        continue;
                    }
                }
                _ => {}
            }
            buf.push(ev);
        }

        if !buf.is_empty() {
            virt.emit(&buf)?;
            buf.clear();
        }
    }

    dev.ungrab()?;
    Ok(())
}
