# rustodoro

Pomodoro timer for i3bar. One process owns the timer, prints [i3bar protocol](https://i3wm.org/docs/i3bar-protocol.html) JSON on stdout, and reads click events on stdin.

## Run

```sh
cargo build --release
```

Point i3bar at the binary. This replaces any existing `status_command`:

```
bar {
    status_command /path/to/rustodoro/target/release/rustodoro
}
```

Reload i3 after editing the config (`i3-msg reload`).

## Usage

- Left click starts the timer, pauses a running phase, or resumes.
- Right click skips to the next phase.
- A finished phase waits (the block is urgent) until the next left click.
- Defaults: 25 minute work, 5 minute short break, 15 minute long break. Every 4th work session is followed by a long break.

The block text is `mm:ss` plus a short phase label (`idle`, `work`, `break`, `long break`).

When a phase ends, rustodoro runs `notify-send` if that command is on `PATH`. A missing notifier is ignored.
