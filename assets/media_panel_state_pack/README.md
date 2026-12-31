# Media panel — rendered UI states

This pack documents the distinct visual states supported by the media-panel concept shown in this conversation.

## Start here

- Open `index.html` after extracting the ZIP to browse and filter all 78 state views offline.
- Open `OVERVIEW.png` for a quick visual index.
- Browse `png/` for the individual numbered PNG state views.
- Read `STATES.md` for the state names, represented interactions, and prototype limits.
- Use `state_catalog.json` to map each image to its state configuration.
- Read `RUST_SCROLLING_GUIDE.md` for the requested guidance on smooth, responsive scrolling in a Rust desktop media browser.

## How the images were produced

These are **static rendered state views**, made from the concept's HTML/CSS, original media thumbnails, and documented interaction state. They are not live browser screenshots. The available browser could not open the local prototype, so an in-process document renderer was used without changing browser security settings.

The renderer resolves the selected theme and state, preserves the actual boat/wave/fog imagery, and supplies explicit thumbnail dimensions where the document renderer does not support a browser layout feature. Hover and keyboard-focus pictures show the intended visual states. The images are design and implementation references; they do not establish runtime behavior, accessibility conformance, or scrolling performance.

For sharper enlarged previews, this export uses the original full-resolution transparent PNGs in place of the prototype's small embedded thumbnails. The artwork and fog opacity are unchanged; the interactive prototype itself was not modified.

## Coverage

The catalogue covers panel and group states, Project/Library scope, menus, searches, all six assets' hover/selection/action-menu states, example usage changes, all six previews on checkerboard/light/dark backgrounds, keyboard focus, example local imports, and narrow/touch layouts.

“All states” here means the distinct supported visual state classes. Arbitrary search text, imported files, and combinations of unrelated selections are unbounded. The index records what is represented and what the prototype does not implement.

The example timeline actions change only a local `Used` indicator in the concept. Record is disabled, and the video is represented by its supplied poster. Missing-media recovery, audio playback, recording, and native operating-system file pickers are not implemented states of this concept.

## Scrolling guidance

The accompanying Rust guide addresses the real application architecture: a single scroll owner, grouped-row virtualization, stable item geometry and identity, background thumbnail processing, bounded CPU/GPU caches, and measured frame deadlines. It includes framework-specific notes for Tauri, egui, Slint, GTK4, and Iced, with primary documentation links.
