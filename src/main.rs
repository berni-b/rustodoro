mod config;
mod notify;
mod protocol;
mod timer;

use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use config::Config;
use protocol::ClickEvent;
use timer::Timer;

fn main() -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || read_clicks(tx));

    let mut timer = Timer::new(Config::default());
    let mut out = io::stdout().lock();
    protocol::write_header(&mut out)?;
    writeln!(out, "[")?;
    out.flush()?;

    let mut first = true;
    loop {
        let now = Instant::now();
        if let Some(transition) = timer.poll(now) {
            notify::phase_changed(transition.to);
        }
        protocol::write_status(&mut out, &timer.block(now), !first)?;
        first = false;
        out.flush()?;

        match rx.recv_timeout(until_next_second()) {
            Ok(click) => apply_clicks(&mut timer, click, &rx),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(())
}

fn apply_clicks(timer: &mut Timer, first: ClickEvent, rx: &mpsc::Receiver<ClickEvent>) {
    apply_click(timer, first);
    while let Ok(click) = rx.try_recv() {
        apply_click(timer, click);
    }
}

fn apply_click(timer: &mut Timer, click: ClickEvent) {
    if click.name.as_deref().is_some_and(|name| name != "pomodoro") {
        return;
    }
    timer.on_click(click.button, Instant::now());
}

fn read_clicks(tx: mpsc::Sender<ClickEvent>) {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };
        if let Some(click) = protocol::parse_click_line(&line)
            && tx.send(click).is_err()
        {
            break;
        }
    }
}

fn until_next_second() -> Duration {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos())
        .unwrap_or(0);
    if nanos == 0 {
        Duration::from_secs(1)
    } else {
        Duration::from_nanos(1_000_000_000 - u64::from(nanos))
    }
}
