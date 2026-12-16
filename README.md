# Hako

> Hako now lives in [Kura](https://github.com/dougrocha/kura/tree/main/hako),
> the one project that uses it. This repo is archived so older versions of Kura
> still build.

Hako stands for "box" in Japanese (箱). It's my Rust library of common
utilities, used by [Kura](https://github.com/dougrocha/kura) and anything else
that needs them.

The TUI pieces sit behind the `tui` feature (on by default). Turn it off with
`default-features = false` to get only the plain utilities, with no terminal
stack.

- **App loop.** Implement `hako::App` (`handle_event`, `on_action`, `render`)
  and call `hako::run(app)`. Input events become actions, and actions are
  handled asynchronously.
- **Component stack.** Components get each event from the top of the stack
  down. A component either lets the event pass on or stops it there, and it can
  queue a callback. Callbacks run after the loop finishes, so they can push or
  pop components without fighting the borrow checker.
- **Terminal.** One tokio task merges keyboard input, a tick timer, and a
  separate render timer, so the tick rate and frame rate are set independently.
- **Widgets.** Text input, scroll list, and form fields with errors.
- **Utilities.** Image type detection from file bytes, terminal image
  rendering, URL helpers, and a clipboard (macOS and Wayland).

## Using it

```toml
hako = { git = "https://github.com/dougrocha/hako", rev = "<commit>" }
```

To work on hako and a user of it together, point the user at your checkout in
its `.cargo/config.toml` instead of editing its `Cargo.toml`:

```toml
[patch."https://github.com/dougrocha/hako"]
hako = { path = "../hako" }
```

## hako-http

`http/` is `hako-http`, an unfinished experiment in writing an HTTP/1.x server
by hand: a request parser and a Router sketch.
