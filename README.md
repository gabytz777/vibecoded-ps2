# vibecoded-ps2

Repository: https://github.com/gabytz777/vibecoded-ps2

Standalone PS/2 keyboard and mouse drivers for `no_std` x86_64 kernels. They
were extracted from the `vibecodedos` kernel and are available separately so
any kernel (or freestanding test harness) can reuse them as-is.

Works out of the box with QEMU's default PS/2 devices (or real 8042-based
hardware). The drivers initialize the controller, translate scancodes into
key events, reassemble 3-byte mouse packets, and queue everything into
allocation-free ring buffers that your kernel polls.

## What it does

- **Keyboard** — scancode set 1 translation with full modifier tracking:
  shift / ctrl / alt / caps-lock, printable characters, plus special and
  Ctrl shortcut keys (Enter, Backspace, Tab, Escape, arrows, Home/End,
  Delete, PageUp/PageDown, Ctrl+C/Q/X/D/L).
- **Mouse** — 8042 auxiliary-port init (enable port, enable IRQ 12, set
  defaults, enable reporting) with timeout-safe ACK handshakes, and the
  standard 3-byte stream reassembly into `MouseEvent { dx, dy, left, right }`.
- Both interrupt handlers are allocation-free and touch only static state,
  so they are safe to call from IRQ context.

## Layout

```text
vibecoded-ps2/
  src/
    lib.rs      hooks + module root (attach() before use)
    keyboard.rs PS/2 keyboard driver (init / interrupt / read_key)
    mouse.rs    PS/2 mouse driver (init / interrupt / try_read_event)
    ring.rs     allocation-free event ring buffer
  README.md
```

## Usage

Add it as a path (or git) dependency:

```toml
[dependencies]
vibecoded-ps2 = { path = "../vibecoded-ps2" }
```

The drivers are kernel-agnostic: they do **not** know how your kernel
schedules, logs, or sleeps. Before calling anything you may install a set of
hooks; until then logging is silent and blocking waits halt the CPU:

```rust
vibecoded_ps2::attach(vibecoded_ps2::Hooks {
    log: crate::serial::log, // any fn(&str)
    idle: || {
        crate::terminal::tick_cursor();
        crate::scheduler::run_pending();
    },
});

if vibecoded_ps2::mouse::init() {
    // GUI cursor works
}
```

Wire the IRQ handlers to `keyboard::interrupt()` (keyboard IRQ 1) and
`mouse::interrupt()` (mouse IRQ 12), then poll:

```rust
// keyboard
if let Some(ev) = vibecoded_ps2::keyboard::try_read_key() {
    match ev {
        vibecoded_ps2::keyboard::KeyEvent::Char(c) => print_char(c),
        vibecoded_ps2::keyboard::KeyEvent::Key(k) => handle_key(k),
    }
}

// mouse
if let Some(ev) = vibecoded_ps2::mouse::try_read_event() {
    move_cursor(ev.dx, ev.dy, ev.left, ev.right);
}
```

Hook requirements:

- `log` — a line logger (COM1 serial is fine). Silent until attached.
- `idle` — called by the blocking `keyboard::read_key()` while it waits for
  input; tick your cursor / scheduler here. Defaults to `hlt`.

Public API:

| Function                            | Purpose                                             |
|-------------------------------------|-----------------------------------------------------|
| `attach(Hooks)`                     | install platform hooks (optional, once)             |
| `keyboard::init()`                  | clear pending input (scancode set 1 already active) |
| `keyboard::interrupt()`             | IRQ 1 handler: read scancode, queue `KeyEvent`      |
| `keyboard::try_read_key() -> Option<KeyEvent>` | next buffered key event (non-blocking)  |
| `keyboard::read_key() -> KeyEvent`  | next key event, blocking (spins idle hook)          |
| `keyboard::keys_pending() -> bool`  | `true` if events are buffered                       |
| `keyboard::flush()`                 | drop all buffered events (e.g. on mode switch)      |
| `mouse::init() -> bool`             | enable port + IRQ 12 + reporting; `false` if absent |
| `mouse::interrupt()`                | IRQ 12 handler: reassemble packet, queue event      |
| `mouse::try_read_event() -> Option<MouseEvent>` | next decoded packet (non-blocking)       |
| `mouse::is_present() -> bool`       | `true` if the mouse ACKed during init               |

## Testing

Boot a kernel using the crate in QEMU (PS/2 devices are on by default):

```sh
qemu-system-x86_64 -m 128M <your-kernel-boot-image>
```

You should see `ps2: keyboard ready` and `ps2: mouse ready` on the log hook,
and typing/moving the mouse should produce events. In `vibecodedos`, the GUI
desktop, terminal and every text box are driven by these two drivers.

## License

Licensed under the **vibecoded-ps2 Attribution License** (see `LICENSE`).
If you use this code — including modified versions or works derived from it —
you must visibly credit the original repository (`vibecoded-ps2`) in your
project's source and/or documentation.

## Notes

- Keyboard is scancode set 1 only (the default; no set switching is done).
- The mouse protocol is the standard 3-byte stream mode (no IntelliMouse
  wheel extensions). `dy` is pre-negated so positive = down on screen.
- Everything is polling-friendly: no allocation, no lazy init in handlers.

## Pairs with

- [vibecoded-desktop](https://github.com/gabytz777/vibecoded-desktop) — the
  win9x-style desktop environment that consumes these drivers' key and mouse
  event types straight from this crate
- [vibecoded-ac97](https://github.com/gabytz777/vibecoded-ac97) — the AC'97
  audio driver
- [vibecodedos](https://github.com/gabytz777/vibecodedkernelultramaxlooksmaxxing) —
  the kernel these drivers were extracted from, where they drive the GUI
  desktop, terminal and every text box