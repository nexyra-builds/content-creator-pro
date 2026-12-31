# Smooth, Fast Scrolling in a Rust Desktop Media Panel

## Scope and implementation priorities

This guide addresses the grouped **Videos / Images / Audio** browser shown in the supplied screenshots. The application’s framework, source code, profiler traces, and operating-system rendering configuration were not provided. The causes below are hypotheses to investigate, not confirmed defects in the application.

The target behavior is immediate response to wheel or trackpad input, consistent movement, readable thumbnails, and stable content positioning while background work finishes. Achieve this by keeping each frame’s work small and predictable. Additional easing cannot compensate for blocked input handling, expensive layout, or large texture uploads.

Implement in this order:

1. Remove file access, extraction, decoding, and blocking waits from the UI path.
2. Render the visible portion of the grouped collection with stable item geometry.
3. Generate thumbnails through a bounded, prioritized background pipeline.
4. Preserve item identity and scroll position when content changes.
5. Reduce unnecessary rebuilds, painting, and resource uploads.
6. Tune motion only after profiling demonstrates reliable frame delivery.

## 1. Diagnose the kind of choppiness

| Observed behavior | Investigate first | Useful comparison |
|---|---|---|
| Movement begins late or trails the gesture | Input interception, queued work, competing animations | Native scrolling with custom wheel handling disabled |
| Placeholders also scroll poorly | Layout, repeated collection rebuilds, excessive rendered items | A fixed-height, virtualized placeholder collection |
| Stutters appear as new thumbnails enter view | File access, video extraction, decoding, texture upload | Cold cache versus warm cache |
| Items jump when images arrive | Thumbnail dimensions or row heights changing | Reserved preview bounds before loading |
| Collapsing a group moves the user somewhere unexpected | Index-based identity or an invalid scroll anchor | Stable asset IDs with explicit anchor restoration |
| Performance worsens after prolonged browsing | Unbounded caches, retained textures, growing queues | Memory and queue depth over repeated passes |

Make these comparisons on the same assets and hardware. A quick average-FPS reading can miss a small number of very noticeable stalls.

## 2. Establish a measurable baseline

Use a release build with profiling support. Record the application version, UI framework version, OS/session type, display scale, refresh rate, viewport size, and asset mix. Keep this information with before-and-after traces.

A 60 Hz display has approximately **16.67 ms** between refreshes; a 120 Hz display has approximately **8.33 ms**. These are complete frame periods, calculated as `1000 / refresh_rate`; the application should leave headroom for scheduling, presentation, and other work.

Instrument input delivery, UI update/layout, drawing, thumbnail queueing, decode completion, and texture upload. Capture frame-interval percentiles, the longest stalls, and input-to-visible-update latency where the framework permits it. Track decoded-memory use, texture memory, cache hits, queue depth, and the number of active rows.

Do not perform synchronous file logging on every scroll event. Buffer or sample diagnostic events so measurement does not create the problem being investigated.

## 3. Give scrolling one owner

Keep the header, tabs, and search outside one media-list scrolling region. Avoid nested vertical scroll containers competing for wheel events. Keep menus as overlays; opening an item menu should not insert a new row and move surrounding assets.

Retain platform wheel and trackpad behavior initially. Preserve pixel versus line deltas and display scaling when custom handling is genuinely necessary. Test an ordinary wheel and a precision touchpad separately.

Do not debounce the visible scroll position. Defer thumbnail prefetching and expensive secondary work instead. Repeated long easing animations can make the panel chase the pointer’s intended position. If custom motion remains necessary after profiling, base it on elapsed frame time and ensure only one controller owns the offset.

## 4. Virtualize the grouped collection

Maintain a logical row model containing group headers and asset rows. In a two-column grid, a row contains up to two assets. Collapsed groups contribute their header but no asset rows.

Keep the asset catalog separate from rendered UI elements. The catalog can contain thousands of records while only the visible rows and a bounded overscan region create UI work. Recompute filtered/grouped ordering when its inputs change, not on every scroll tick.

Use predictable dimensions wherever possible:

- Reserve the thumbnail aspect ratio before its pixels arrive.
- Reserve a consistent filename area, including a defined wrapping limit.
- Keep loading, selected, hovered, and loaded states the same size.
- Position usage badges and contextual actions over existing bounds.

For fixed-height rows, visible-range calculation is straightforward arithmetic. For mixed header and asset heights, maintain cumulative row heights and find the viewport range efficiently. Avoid measuring every preceding row for each input event.

Overscan should cover a modest area beyond the viewport. A proposed starting point is roughly one viewport above and below, then tune using traces. Cap velocity-dependent expansion; a fast gesture must not trigger decoding of the entire collection.

### Stable identity and anchoring

Use stable asset and group IDs, never the current display index, as identity. Before a structural update, record the top visible asset ID and its offset within the viewport. After the update, restore that relationship.

If the anchor is removed or its group collapses, choose a documented fallback such as the surviving group header or nearest surviving row. Search may intentionally reset the view; ordinary thumbnail arrivals should not. If responsive resizing changes the number of columns, preserve the same visible asset rather than blindly retaining the previous raw pixel offset.

Check an asynchronous result’s asset ID, source version, and request generation before applying it to a recycled row. A result arriving late must never become another asset’s thumbnail.

## 5. Use a demand-driven thumbnail pipeline

The visible-range update should produce lightweight thumbnail requests. It must not perform decoding itself.

1. Check whether an appropriately sized preview already exists.
2. Display that preview or a fixed-size placeholder immediately.
3. Queue missing work with visible items ahead of overscan items.
4. Extract/decode outside the UI thread using bounded concurrency.
5. Return the asset ID, request generation, dimensions, and preview result.
6. Coalesce completed results into bounded UI updates.
7. Upload textures gradually, using the measured frame budget.

Select thumbnail dimensions from the displayed size and device scale, preferably from a small set of size classes. Do not decode every source at full resolution merely to display a tiny preview. Keep original media available for intentional full-size inspection.

Deduplicate in-flight requests. Deprioritize work that is no longer visible and discard stale results. Keep queue capacity bounded so a long fling cannot leave minutes of obsolete work waiting behind it.

### Rust execution boundaries

Use pure functions for range selection, grouping, cache-key construction, and priority decisions. Keep mutable scheduler and cache ownership explicit. Send lightweight results to the UI; do not hold a shared mutex while extracting a frame, decoding an image, or updating widgets.

`async` alone does not make CPU-heavy work nonblocking. Tokio’s `spawn_blocking` provides a blocking-work pool, but its default thread limit is deliberately large. Limit CPU-heavy decode jobs with a semaphore or a dedicated bounded CPU executor. Once a `spawn_blocking` task starts, aborting its handle does not stop it. Use cooperative cancellation where the decoder permits it and reject stale results independently. [Tokio: spawn_blocking](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html)

Choose an initial concurrency limit on the target machine and measure it. More workers can increase CPU contention and simultaneous uploads. Avoid a thread per asset and avoid consuming every available core during interactive scrolling.

## 6. Budget CPU and GPU caches by bytes

| Cache | Contents | Eviction considerations |
|---|---|---|
| Persistent preview cache | Encoded small thumbnails | Source validity, storage budget, regeneration cost |
| Decoded-memory cache | Display-sized pixel buffers | Byte limit, recent use, visible-item priority |
| Texture cache | Uploaded rendering resources | GPU budget, visible references, framework lifecycle |

Key previews by stable source identity/version, thumbnail size class, selected video poster position where relevant, and thumbnail-generation version. Invalidate changed sources deliberately. Use byte-based limits because image dimensions and formats vary widely.

A 1536 × 1024 image at four bytes per pixel requires **6 MiB** for one uncompressed pixel buffer. Its compressed PNG size and transparent area do not reduce that buffer calculation. Additional copies, renderer alignment, or mipmaps can increase actual memory use. The boat and fog layers therefore need small panel previews even though much of their canvas is transparent.

Retain texture handles while unchanged previews remain cached. Repeated upload/destruction during scrolling defeats the cache. Respect the framework’s required thread and lifetime rules for graphics resources.

## 7. Keep updates and painting local

Updating one thumbnail should not replace the whole catalog, reconstruct every card, or recalculate all metadata. Publish a small identified change and invalidate only the relevant UI region when the framework supports it.

Coalesce bursts of worker completions. A background pipeline that finishes thirty images together can still stall the UI if all thirty are synchronously installed and uploaded in one frame.

The visual redesign should remove permanent action footers, repeated large buttons, excessive nested backgrounds, and layout-changing hover effects. Profile blur, large shadows, and translucent overlays before retaining them across many cards. Avoid making every asset its own permanent compositor layer.

Delay incidental animated/video previews while the user is actively scrolling. Keep explicit preview behavior available, with a bounded number of active decoders.

## 8. Apply the correct framework path

### Tauri and a WebView frontend

Rust-side optimization cannot repair a frontend that renders thousands of cards or forces repeated layout. Profile the WebView’s scripting, layout, paint, and compositing alongside Rust scheduling and IPC.

Keep scrolling local to the frontend. Request ranges or batches of missing previews, not a Rust command for every wheel event or every frame. Return bounded updates; avoid repeatedly serializing the complete collection or embedding large image payloads in catalog updates. Tauri documents commands, asynchronous commands, and channels; select the mechanism appropriate to the data flow. [Tauri: Calling Rust from the frontend](https://v2.tauri.app/develop/calling-rust/)

`scroll-behavior: smooth` concerns navigation/API-triggered scrolling; it does not change user-initiated wheel scrolling. It is therefore not a fix for the reported choppiness. [MDN: scroll-behavior](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/scroll-behavior)

### egui

Use `ScrollArea::show_rows` for predictable-height rows. For grouped or variable-height content, `show_viewport` exposes the visible region for custom range logic. For a grid, treat each grid row as the virtualization unit. [egui: ScrollArea](https://docs.rs/egui/latest/egui/containers/scroll_area/struct.ScrollArea.html)

Retain the `TextureHandle` returned by `load_texture`; avoid uploading an unchanged image in every UI pass. Apply completed background results through the appropriate UI integration and request repaint when new content is available. [egui: Context](https://docs.rs/egui/latest/egui/struct.Context.html)

### Slint

Use `ListView` when the collection needs visible-item instantiation. A generic scrolling container does not itself establish the same delegate behavior. Keep the model independent of expensive image processing. [Slint: ListView](https://docs.slint.dev/latest/docs/slint/reference/std-widgets/views/listview/)

Schedule worker results back onto the GUI event loop through `invoke_from_event_loop`, using the required ownership/lifetime pattern. [Slint: invoke_from_event_loop](https://docs.rs/slint/latest/slint/fn.invoke_from_event_loop.html)

### GTK4 with Rust bindings

Use `GridView` or `ListView` with its model/factory architecture and place it directly in a `ScrolledWindow` so it can work with the viewport. Recycled item widgets must be rebound correctly; persistent selection and asset state belong in the model. Validate identity when asynchronous thumbnails arrive. [GTK4: List widget overview](https://docs.gtk.org/gtk4/section-list-widget.html)

Check the installed GTK version before choosing grouping/header APIs; do not assume the newest online API is available on every target distribution. [GTK4: GridView](https://docs.gtk.org/gtk4/class.GridView.html)

### Iced

For the released Iced 0.14.0 documentation checked here, wrapping a large `Column` in `Scrollable` does not automatically virtualize that child tree. Verify a virtualization strategy compatible with the application’s exact locked version. `Lazy` caches a widget tree based on dependencies; that is a different concern from limiting the collection to visible items. [Iced 0.14.0: Scrollable source](https://docs.rs/iced_widget/0.14.0/src/iced_widget/scrollable.rs.html) · [Iced: Lazy](https://docs.rs/iced/latest/iced/widget/struct.Lazy.html)

Pin implementation guidance to `Cargo.lock` and installed system dependencies. Development documentation can expose APIs absent from a released version.

## 9. Proposed acceptance targets

These are starting engineering targets to agree on and validate, not demonstrated results or universal guarantees. Use a fixed representative mixed-media collection and the intended minimum-supported hardware.

| Area | Proposed acceptance target |
|---|---|
| Warm-cache scrolling | At least 99% of observed frame intervals within one refresh period plus explicitly recorded measurement tolerance |
| Long stalls | No application-attributable UI stall exceeding 50 ms during the agreed warm-cache scrolling run |
| Cold-cache responsiveness | Scrolling and selection continue while fixed-size placeholders wait for thumbnails |
| Input latency | Target a visible response within two refresh periods; measure end-to-end where possible |
| Geometry | No list movement caused by thumbnail arrival, hover, or selection |
| Anchoring | Group changes preserve the defined anchor/fallback behavior |
| Memory and work queues | Declared byte/queue limits remain bounded during repeated browsing |
| Correctness | No stale thumbnail appears on a recycled card |

Run cold and warm cache passes, direction reversals, group collapse/expand, searches, panel resizing, and thumbnail completion bursts. Check wheel and touchpad input. Investigate graphics-driver or software-rendering behavior only when traces point there; do not make acceleration flags, BLAS, OpenMP, or additional threads the default remedy.

## Engineering handoff checklist

- [ ] Framework, locked version, OS stack, and baseline trace are recorded.
- [ ] One scrolling region owns the media content.
- [ ] UI work contains no synchronous media I/O, extraction, or decoding.
- [ ] Grouped rows are virtualized with stable IDs and reserved dimensions.
- [ ] Collapse, filtering, and resize have explicit scroll-anchor behavior.
- [ ] Thumbnail requests are deduplicated, prioritized, bounded, and versioned.
- [ ] Worker completion and texture uploads are budgeted rather than burst-applied.
- [ ] Decoded-memory and GPU caches have explicit byte limits.
- [ ] Menus and selection do not change card geometry.
- [ ] Cold/warm-cache traces and the agreed acceptance results accompany the change.
