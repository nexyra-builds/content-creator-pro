# Local startup patch

This copy retains `iced_winit` 0.13.0 from the local crates.io cache, upstream
Iced revision `9458967963411b04dd8d41aa06b6349fbeb7a1f6`, directory `winit`.
The MIT license is copied from the cached Iced 0.13.1 distribution of the same
project. Dependency versions and upstream source are unchanged except for the
changes listed below. Registry markers, examples and separate tests are omitted. Each Rust source file has a CC-08 / CC-47 ownership comment required by the existing workspace inventory check; these comments do not change upstream behavior.

For CC-08 / CC-47, the opt-in `initial-fullscreen` feature applies winit's
`Fullscreen::Borderless(None)` to the first native application window's creation
attributes. It leaves monitor selection to winit/the window system, leaves the
hidden compositor bootstrap window untouched, and does not affect later windows
or Web builds. The desktop enables this feature explicitly.

Mode changes request fullscreen before changing visibility, avoiding Iced's
previous show-then-fullscreen ordering. No new application function, platform
handle access or Iced core API is introduced.

The two event-receive sites use `try_recv` instead of `try_next`, which is
deprecated in the locked `futures-channel` 0.3.34. Their queue semantics are
preserved: the synchronous control loop stops on either `Empty` or `Closed`;
the asynchronous event loop awaits only on `Empty` and terminates on `Closed`.
Buffered messages are still consumed immediately. This is a source compatibility
adjustment, with no dependency upgrade or warning suppression.

Native qualification remains required. In pinned winit 0.30.13, Wayland requests
the initial fullscreen mode before its initial surface commit and waits for the
initial configure. macOS applies initial fullscreen before ordering the window
visible. X11 defers fullscreen until a visibility notification; the patch cannot
promise that every window manager presents the first frame at the final size.
X11's default constructor size is not replaced with a primary-monitor guess:
the first application window has no previous monitor, and its window-manager or
pointer-selected display may differ from the primary display. Requesting a size
after creation is asynchronous and would not provide a first-frame guarantee.

No new tests or native presentation measurements are included with this patch.

CC-51 / CC-84 additionally handles the pinned runtime's `RunWithHandles` action
by borrowing the live native window and its matching display connection. Native
file dialogs can now be parented on X11, Wayland, Windows and macOS without
constructing unsafe replacement handles. See `../iced_runtime/PATCHES.md`.
