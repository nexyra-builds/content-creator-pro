# Native file-dialog parent handles

This copy pins `iced_runtime` 0.13.2 from the local crates.io cache, upstream
Iced revision `b1c13e285ee6009a3c547ffb12038b0ca91c4d35`, directory `runtime`.
The MIT license is retained from the cached Iced distribution. Registry markers,
examples and separate tests are omitted. No tests or test cases were added.

CC-51 / CC-84 adds `window::WindowHandles`, `Action::RunWithHandles`, and
`window::run_with_handles`. The existing vendored `iced_winit` window-action
handler borrows both handles from the actual live native window before invoking
the callback. Existing `run_with_handle` behavior is unchanged. The extra display
handle lets the native file chooser export its Wayland parent correctly, alongside
X11, Windows and macOS ownership. No display pointers or window IDs are invented.

The desktop prepares the existing rfd asynchronous dialog builder with those
handles. Import, Open, Save/Save As, relink, portable-project secondary dialogs,
and export destination dialogs all reuse that parent. Media probing and delivery
remain on their existing background paths. A CC-51 / CC-84 comment at the start of
each retained Rust source records ownership for the repository inventory check.

Native Windows, macOS and Wayland interaction qualification remains outstanding;
local Linux verification is recorded in the desktop evidence, not inferred from
this source change. This is a parent/stacking repair, not a codec or performance
claim.
