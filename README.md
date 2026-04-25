# scroll-fix

Linux user-space daemon that debounces mechanical mouse wheel bounce via `evdev` + `uinput` passthrough.

## Problem

Mechanical encoders emit spurious direction inversions within ~60ms of a real scroll event. These ghost events manifest as accidental opposite-direction scrolls.

## Architecture

```
Physical Device (/dev/input/eventX)
        │
   EVIOCGRAB (exclusive)
        │
   ┌────▼────┐
   │ main.rs │  fetch_events() loop
   └────┬────┘
        │
   ┌────▼────┐
   │ Filt    │  signum() time-delta debounce
   └────┬────┘
        │
   ┌────▼────┐
   │ virt    │  VirtualDevice::emit()
   └────┬────┘
        │
Virtual Device (uinput)
        │
   Userspace consumers (libinput, X, Wayland)
```

- **Exclusive grab** on the physical node. All consumers read from the virtual replica.
- **Pass-through** every event except `REL_WHEEL` / `REL_WHEEL_HI_RES`.
- **Debounce**: if scroll direction inverts within 60ms, drop the event. State otherwise updates.
- **Signal handling**: `SIGINT`/`SIGTERM` flip an `AtomicBool`, breaking the loop. `Device::ungrab()` releases the lock before exit.

## Modules

| Path | Responsibility |
|---|---|
| `core/filter` | `Filt` — tracks `dir: i32` + `ts: Instant`, applies threshold check |
| `sys/dev` | `Dev` — opens device, handles `EACCES` (exit 77), grab/ungrab |
| `sys/virt` | `mk()` — replicates physical device capabilities into `VirtualDeviceBuilder` |
| `sys/sig` | `init()` — `ctrlc` + `termination` feature → `Arc<AtomicBool>` flag |

## Build

```bash
cargo build --release
```

Requires Rust Edition 2024 (1.85+). No extra crate features needed.

## Install

```bash
sudo cp target/release/scroll-fix /usr/local/bin/
sudo cp dist/scroll-fix.service /etc/systemd/system/
sudo cp dist/90-scroll-fix.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo systemctl daemon-reload
sudo systemctl enable --now scroll-fix.service
```

## Run

```bash
sudo scroll-fix /dev/input/eventX
```

Find your node:

```bash
cat /proc/bus/input/devices | grep -B5 -A10 mouse
```

## Test

```bash
cargo test
```

7 unit tests cover: same-direction passthrough, inversion within/after threshold, zero-value, hi-res 120-unit accumulator, bounce sequences, double reversal.

## Performance

| Metric | Observed |
|---|---|
| RSS | ~2.6 MB |
| CPU idle | 0% (blocked on `read(2)`) |
| Per-event overhead | `signum()` + `Instant` compare (~ns) |
| Non-scroll path | zero allocation, straight `emit()` |

## Debounce Threshold

Default: **60ms**. Edit in `main.rs`:

```rust
let mut filt = Filt::new(Duration::from_millis(60));
```

Lower = less latency, more bounce leakage. Higher = cleaner filter, slower direction change response.

## Uninstall

```bash
sudo systemctl disable --now scroll-fix.service
sudo rm /etc/systemd/system/scroll-fix.service
sudo rm /etc/udev/rules.d/90-scroll-fix.rules
sudo rm /usr/local/bin/scroll-fix
sudo udevadm control --reload-rules
sudo systemctl daemon-reload
```
