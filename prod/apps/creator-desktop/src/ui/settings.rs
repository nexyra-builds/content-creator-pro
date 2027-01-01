//! CC-49 / CC-56. Shared settings navigation. The tab strip and action row stay accessible
//! when the content is taller than the available logical viewport.
use super::performance_page::performance_page;
use super::*;
use crate::accessibility::{Action, Ink, MAX_FONT_PERCENT, MIN_FONT_PERCENT};
use creator_ipc::capture::Scene;
use iced::widget::column;

// CC-55. Stable command, binding, glyph, heading and instruction. Register new
// commands here alongside their dispatch and spotlight target. Primary entries
// also populate the shortcut editor, defaults and preference migration.
pub(crate) type ShortcutRow = (&'static str, &'static str, &'static str, &'static str, &'static str);
pub(crate) const SHORTCUTS: &[(&str, &[ShortcutRow])] = &[
    ("Projects & media", &[
        ("new", "Primary+N", "New", "New project", "Start a fresh project. You’ll get an empty timeline for your next edit."),
        ("open", "Primary+O", "Media", "Open project", "Choose a saved project. Your timeline and edits reopen together."),
        ("save", "Primary+S", "Save", "Save project", "Save your current edits. You can pick up where you left off."),
        ("save-as", "Mod+Shift+S", "Save as", "Save as", "Choose a different name or location. Your original project stays intact."),
        ("import", "Primary+I", "Import", "Import media", "Media → + Add → Import files. Choose one or more files to add to Project. Use + Add → Record for a recording."),
        ("export", "Primary+E", "Export", "Export video", "Open the export panel. You can choose output settings before rendering."),
    ]),
    ("Timeline", &[
        ("undo", "Primary+Z", "Undo", "Undo", "Reverse the last edit in a saved project. The timeline returns to its previous state."),
        ("redo", "Primary+Shift+Z", "Redo", "Redo", "Reapply the edit you just undid. The change appears on the timeline again."),
        ("animation", "Primary+Shift+G", "Animation studio", "Open Animation studio", "Use Manual or Script library locally. ChatGPT requires OpenAI enabled and a saved API key in Settings → AI. Deploy to a new Video layer for transitions, or select an existing video for a transparent Graphics overlay."),
        ("range-tool", "Primary+Shift+A", "Select range", "Select range", "Drag across a layer to highlight time in yellow. Drag either yellow edge to resize just that side. Drag on the ruler to select all layers."),
        ("move-tool", "Primary+Shift+D", "Move clip", "Move clip", "Choose Move clip. Drag the middle of a clip to slide the entire layer, keeping gaps and linked audio in sync. The earliest clip stops at zero. Double-click a clip and hold the second click to move it alone into free space on this layer or a matching layer. On the same layer, edits travel with their clips. Changing layers clears only the lifted clip’s edits and its transitions. Undo restores them. Hold near the left or right edge to scroll. Move inward to stop scrolling. Release to drop or press Esc to cancel. Shift-drag to select time."),
        ("gesture-still-trim", "Drag", "Timeline", "Resize an image", "Hover over an image edge for the horizontal resize cursor. Drag the right edge of the left image at a shared cut. Later clips on the layer move together as the image grows or shrinks. Transitions follow the cut. A gap fills before anything moves. The left edge adjusts only the start. Yellow handles resize a highlight. Hold Alt to bypass snapping."),
        ("duplicate", "Primary+D", "Copy", "Duplicate a clip", "Select a clip and duplicate it. The copy follows the original and later clips move together."),
        ("join", "Primary+J", "Link", "Join consecutive cuts", "Select the first of two adjacent cuts from the same source. Matching cuts become one clip."),
        ("snap", "Primary+Shift+M", "Snap", "Toggle snapping", "Align nearby cuts as you drag. You can temporarily bypass snapping during a drag."),
        ("link", "Primary+Shift+K", "Link", "Link or unlink audio", "Select a clip to separate its audio or link matching cuts. Unlinked edges can move independently."),
        ("before", "Primary+Alt+B", "Split", "Cut before playhead", "Review the time before the playhead. Confirm to remove it and shift later clips left."),
        ("after", "Primary+Alt+E", "Split", "Cut after playhead", "Review the time after the playhead. Confirm to end your edit here."),
        ("split", "Primary+K", "Split", "Split at playhead", "Drag the playhead inside a clip and click the scissors or use this shortcut. Select a clip to target its lane when tracks overlap. Linked sound splits with the video."),
        ("copy", "Primary+C", "Copy", "Copy range", "Click a timeline clip and copy it to duplicate the clip on a new layer. Drag to copy a time range instead."),
        ("paste", "Primary+V", "Paste", "Paste range", "Move the playhead and paste. A copied clip creates a new layer of the same type. A copied range uses the existing placement controls."),
        ("delete", "Delete|Backspace", "Trash", "Delete selection", "Select a clip, layer or range. Review the confirmation before removing it."),
        ("select", "↑|↓", "Layers", "Select a clip", "Move to the previous or next timeline clip. Your next edit targets that clip."),
        ("nudge", "Alt+←|Alt+→", "Nudge", "Nudge a clip", "Move the selected clip one frame earlier or later. You can fine-tune its timing without dragging."),
        ("commands", "F8", "Focus", "Browse commands", "Use Up and Down to choose a command. The window title gives its name and availability. Enter runs it and Escape closes the list."),
        ("position", "F6", "Focus", "Go to a time", "Pause the video and enter a position in milliseconds. The playhead jumps to that time."),
        ("rename", "Enter|Tab", "Text", "Finish renaming", "Double-click a layer name and type a new one. Press either key to save it, or Esc to cancel."),
    ]),
    ("Playback", &[
        ("play", "Primary+L", "Play", "Play or pause", "Start or pause playback. Pause on a frame to inspect the cut."),
        ("space", "Space", "Pause", "Quick play or pause", "Press Space outside a text field. Playback toggles without moving your pointer."),
        ("stop", "Primary+Shift+L", "Stop", "Stop playback", "Stop the preview. The playhead returns to the start of the playback range."),
        ("previous", "←", "Previous", "Step backward", "Pause and move the playhead back 1/60 of a second."),
        ("next", "→", "Next", "Step forward", "Pause and move the playhead forward 1/60 of a second."),
        ("ten", "Shift+←|Shift+→", "Nudge", "Take a larger step", "Pause and move backward or forward by 1/6 of a second."),
        ("in", "Primary+[", "In", "Mark in", "Set the start at the playhead. In Focus here, mark In and Out to time the camera move."),
        ("out", "Primary+]", "Out", "Mark out", "Set the end at the playhead. Playback stops at this point."),
    ]),
    ("Recording", &[
        ("record", "Primary+R", "Record", "Recording controls", "Open Record. You can choose your capture sources before starting."),
        ("take", "Primary+Shift+R", "Video", "Start, pause or resume", "With the editor focused, start from a live preview. Press again to pause or resume the same take."),
        ("finish", "Primary+Alt+R", "Stop", "Stop and save", "Finish the active recording with the editor focused. The saved take is imported into your project."),
    ]),
    // CC-55. These gestures depend on a field or pointer target. They are
    // guide entries only and must never become global keyboard bindings.
    ("While editing", &[
        ("gesture-transition", "Drag", "Transitions", "Blend two pictures", "Drag across one cut on Graphics or Video. For a cut between rows, drag across the ruler. Click Transitions in the timeline toolbar, then choose a card such as Iris. Check Replay and Original, then click Apply to timeline. Select the saved range to bypass or remove it. J-Cut and L-Cut need linked sound."),
        ("gesture-group", "Shift+Click", "Select range", "Move clips together", "Click a clip, then Shift-click other clips on the same row. Release Shift and drag a selected clip horizontally to move them together. Shift-click again to remove a clip from the group."),
        ("gesture-dilation", "Enter", "Timeline", "Time dilation", "Use the field beside Actions to make editing space. Type 15 for 15 minutes or 12:36 for 12 minutes and 36 seconds. Press Enter or click away. Drag clips or highlight time in the added space. Clear the field to fit all layers. The ruler never shortens a clip or adds blank time to exports."),
        ("gesture-range", "Shift+Drag", "Select range", "Draw a new range", "Drag inside the yellow selection to move it. Hold Shift and drag to start a new range there. Use the ruler for all layers."),
        ("gesture-snap", "Alt+Drag", "Snap", "Bypass snapping", "Hold the modifier while moving a clip or adjusting a range. Release it to use your usual snap setting."),
        ("gesture-cancel", "Esc", "Back", "Cancel a drag", "Press before releasing the mouse to cancel an overlay drag, cancel a clip move or restore the previous range."),
        ("gesture-camera", "Click", "Focus", "Aim a zoom", "Highlight time within one image or video. Open Focus here → Focus, set the zoom limit and click the picture to place the target. Drag the target to reposition it. Choose Bézier for eased motion or Linear for a steady rate. Apply focus completes the zoom and return within the highlight. Each ramp uses up to 400 ms and shortens on tighter ranges. Set a pause with the input or slider in seconds or milliseconds. Zero uses the full highlighted time."),
        ("gesture-highlight", "Drag", "Focus", "Highlight a target", "In Focus, click the subject and choose Circle, Square or Rectangle. Drag an edge or a white handle. The center stays put. Drag a rectangle corner to change both dimensions. Mix the outline color with the RGB sliders. Choose Glow and Fade in / out as needed. Turn on Vignette to tint and blur outside the shape. Choose Apply focus."),
        ("gesture-burns", "Delete / Esc", "Focus", "Draw a Ken Burns path", "Highlight one clip. Open Focus here → Ken Burns. Keep Bézier for rounded turns, choose Spline for broader curves or Linear for straight legs. Choose a Zoom limit above 100%. Click a starting point and one or more destinations. Drag anchors to adjust. Delete or Undo point removes the last anchor. Esc or Finish path detaches the line. Edit path resumes drawing."),
        ("gesture-scan", "Click", "Focus", "Control scan timing", "Select a clip without highlighting time to use Camera speed (%). The full scan can extend the clip into empty space and then push later clips on the same layer. Video needs unused footage to extend. To set the duration yourself, highlight time within the clip. Drag either yellow edge to adjust the timing. Apply Ken Burns reaches every anchor within the highlight. Enter a pause in seconds or milliseconds to hold each anchor, including the first and last. Use zero for continuous motion."),
        ("gesture-stack", "Right-click", "Focus", "Stack Parallax layers", "Choose + Track → Parallax. Right-click a layer to add media. Layer 1 is nearest. Click + beside Parallax to add a more distant layer. Drag names inside the stack to reorder."),
        ("gesture-depth", "Drag / Delete / Esc", "Focus", "Adjust parallax", "Open Focus here → Parallax. Click a layer name for the entire row or highlight a section. Choose 2D layers. Set Travel, Push and Blur. Use the default pan or click to add path points. While drawing, Delete removes the last point. Esc detaches the line and keeps the points. Choose Apply parallax."),
        ("gesture-planes", "Click", "Focus", "Pan a 3D camera", "Select a layer and choose 3D camera. Set a higher Depth Z on distant layers. Set Camera pan, Camera push, Blur, Warmth and Grain, then Apply parallax. Repeat for each layer."),
        ("gesture-camera-review", "Space", "Focus", "Review a camera move", "After applying, use Space to pause. To revise, highlight the same time, open Focus here and scroll to the saved move. Choose Edit, adjust it and apply again, or choose Remove. Use Undo to reverse the last change."),
        ("gesture-time", "Enter", "Focus", "Apply a time range", "Pause and press F6. Type From and To in milliseconds, then confirm in either field. Choose Preview selection to watch that range. Help → First edit tips shows how to apply and undo an edit."),
        ("gesture-shots", "F6", "Focus", "Review shot suggestions", "Press F6 and choose Shot suggestions. Adjust sensitivity, then use Show frame, Previous or Next to inspect a change. Approve or reject the suggestion without cutting the clip or its audio. Settings → Performance shows the backend and time for the last uncached video analysis in this project."),
        ("gesture-speed", "Enter", "Play", "Apply custom speed", "Hover over the picture for zoom, Speed, Resolution and Background. Finish direct edits or press Esc to stop targeting. Moving to the transport hides the floating controls. Select a video range or clip, then enter 0.25 to 4 under Speed. Without a selection the whole video row changes. Speed up waiting finds quiet still intervals to keep, shorten or accelerate. Editor speed affects export. Studio speed affects only the preview."),
        ("gesture-media", "Click", "Media", "Place media", "Open an asset’s three dots with a click, right-click or Shift+Enter when focused. Choose Add to timeline or Remove from timeline. Library lets you place a source again. Use the panel menu for Show in timeline or Delete. Preview opens a larger view. Click its details for Properties, use Background to inspect transparency and press Esc to close."),
        ("gesture-captions", "Click", "Captions", "Transcribe narration", "Choose a narration track in Captions and select Transcribe. Review the timed text, optionally translate it, then choose Apply captions. Transcription and translation require OpenAI and your approval."),
        ("gesture-traces", "Mod+Click", "Audio", "Combine audio traces", "In Acoustic Signal Tracing, click a trace to hear it alone. Hold the modifier and click other traces to change the mix. On Mac, Control also works."),
        ("gesture-trace-play", "Space", "Audio", "Play or pause tracing", "With Acoustic Signal Tracing open, Space pauses or resumes audio. Drag the white playhead to seek. Open a trace’s three-dot menu to toggle Mute or play that source alone. Amber means muted. Green means playing solo. Click Play again to pause."),
        ("gesture-trace-snip", "Shift+Drag", "Audio", "Pan and snip a trace", "In Acoustic Signal Tracing, scroll or swipe with two fingers to zoom. Drag to pan, or choose Fit. Shift-drag across one trace, then choose Snip to silence that segment without shifting time. Listen or undo a snip before applying the mix. Changing scope discards the preview."),
        ("gesture-pin", "Enter", "Record", "Confirm recording access", "Type the displayed PIN and confirm. Press Esc to dismiss the request."),
        ("gesture-background", "Enter", "Video", "Save a background name", "In Settings → Devices, edit the selected camera background’s name and confirm."),
        ("gesture-studio", "Esc", "Animation studio", "Close Animation studio", "Return to the editor. Rendering continues in the background. Open the finished preview from its notification or reopen Animation studio. Stop cancels the render."),
    ]),
    ("Navigation & help", &[
        ("settings", "Primary+Comma", "Settings", "Settings", "Open Settings. You can adjust performance, accessibility and device preferences."),
        ("search", "Shift+F6", "Search", "Search media", "Type part of a name to filter Project or Library. Click a group heading to expand or collapse it. Use + Add → Locate missing media to find a missing file or search a folder."),
        ("tab", "Tab", "Next", "Next field", "Move focus to the next field. You can type there without reaching for the mouse."),
        ("backtab", "Shift+Tab", "Previous", "Previous field", "Move focus back one field. You can correct an earlier entry."),
        ("escape", "Esc", "Back", "Go back", "Dismiss a menu or guide highlight, clear the current selection, go back a panel or leave full screen."),
        ("file", "Alt+F", "Media", "File menu", "Open File. Project, import and save commands appear together."),
        ("help", "Alt+H", "Help", "Help menu", "Open Help. You can find documentation or report a problem."),
        ("docs", "F1", "Book", "Documentation", "Open the documentation when configured. The guide opens in your browser."),
        ("quit", "Primary+Q", "Close", "Quit", "Close the editor. You can save unsaved project changes before leaving."),
    ]),
];

// CC-193. Tiny pre-rendered RGBA thumbnails have stable handle identities.
// Full-resolution JPEGs stay in the capture worker, outside the UI draw path.
static SCENE_TILES: std::sync::LazyLock<[(Scene, &str, w::image::Handle); 10]> =
    std::sync::LazyLock::new(|| {
        let tile = |pixels: &'static [u8; 160 * 90 * 4]| {
            w::image::Handle::from_rgba(160, 90, pixels.as_slice())
        };
        [
            (
                Scene::Atrium,
                "Atrium",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/atrium.rgba"
                )),
            ),
            (
                Scene::Crystal,
                "Crystal",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/crystal.rgba"
                )),
            ),
            (
                Scene::Earthrise,
                "Earthrise",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/earthrise.rgba"
                )),
            ),
            (
                Scene::Lounge,
                "Lounge",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/lounge.rgba"
                )),
            ),
            (
                Scene::Library,
                "Library",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/library.rgba"
                )),
            ),
            (
                Scene::Garden,
                "Garden",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/garden.rgba"
                )),
            ),
            (
                Scene::Executive,
                "Executive",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/executive.rgba"
                )),
            ),
            (
                Scene::Loft,
                "Loft",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/loft.rgba"
                )),
            ),
            (
                Scene::Study,
                "Study",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/study.rgba"
                )),
            ),
            (
                Scene::Skyline,
                "Skyline",
                tile(include_bytes!(
                    "../../../../crates/creator-studio/assets/scenes/skyline.rgba"
                )),
            ),
        ]
    });

pub(super) fn settings(e: &Editor, size: Size) -> El<'_> {
    let display = &e.appearance;
    let tr = |key: &'static str| display.catalog.as_ref()
        .and_then(|c|c.entries.iter().find(|(k,_)| k==key)).map_or(key,|(_,v)|v.as_str());
    let first = e.perf.config.as_ref().is_some_and(|c| c.setup_pending);
    use crate::recording::Action as Record;
    let security = e.recorder.security;
    let devices = e.recorder.devices;
    let capturing = e.recorder.commands.is_some();
    let reading = display.editing;
    let margin = (size.width * 0.032).clamp(10., 48.);
    let width = (size.width - 2. * margin).clamp(1., 1640.);
    let page_width = (width - 12.).max(1.);
    let compact = width < 624.;
    let top = (size.height * 0.091).clamp(48., 78.);
    let gap = (size.height * 0.016).clamp(7., 18.);
    let content_height = (size.height - top - gap * 3. - 41.).max(1.);
    let icon_size = (top * 0.59).clamp(28., 45.);
    let header_gap = if compact { 6. } else { 12. };
    let mut header = row![art(svg(ICON.clone()).width(icon_size).height(icon_size))]
        .spacing(header_gap)
        .align_y(Center)
        .height(top);
    // Keep the tab strip reachable before allocating space to the wordmark.
    let show_label = width >= 1170.;
    let room = width - icon_size - 34. - 752. - 4. * header_gap
        - if show_label { 126. } else { 0. };
    let stacked = width < 1010.;
    if stacked || room > 92. {
        header = header.push(
            art(w::image(WORDMARK.clone())
                .width((width * 0.31).min(415.).min(if stacked { width * 0.55 } else { room }))
                .height(top * 0.5)
                .content_fit(iced::ContentFit::Contain)),
        );
    }
    header = header.push(horizontal_space());
    if show_label {
        header = header.push(glyph("Settings")).push(hint(if first {
            "First setup"
        } else {
            tr("Settings")
        }));
    }
    header = header.push(tool(
        if e.fullscreen_titlebar.active { "Exit full screen" } else { "Full screen" },
        M::EditorFullscreen,
        false,
        34.,
    ));
    let tab = |name, access| {
        pill(
            name,
            M::Appearance(Action::Tab(access)),
            if !e.scene.settings && !e.guide && !devices && !security && reading == access {
                2
            } else {
                0
            },
        )
        .on_press_maybe((!capturing).then_some(M::Appearance(Action::Tab(access))))
        .width(Fill)
        .height(34)
    };
    let performance = if !reading
        || !e
            .perf
            .config
            .as_ref()
            .is_some_and(|c| c.settings != e.perf.draft)
    {
        tr("Performance")
    } else {
        "Performance •"
    };
    let accessibility_label = if !reading && display.active != display.draft {
        "Accessibility •"
    } else {
        tr("Accessibility")
    };
    let security_tab = pill(
        tr("Security"),
        M::Record(Record::Security),
        if security { 2 } else { 0 },
    )
    .width(Fill)
    .height(34);
    let devices_tab = pill(
        tr("Devices"),
        M::Record(Record::Devices),
        if devices { 2 } else { 0 },
    )
    .width(Fill)
    .height(34);
    let guide = pill(tr("How-to Guide"), M::Guide, if e.guide { 2 } else { 0 })
        .on_press_maybe((!capturing && !e.perf.saving && !display.saving).then_some(M::Guide))
        .width(Fill).height(34);
    let logs = pill(tr("Logs"), M::Diagnostics(crate::diagnostics::Action::Open), 0)
        .width(Fill).height(34);
    let models = pill("AI", M::Scene(crate::SceneAction::Settings), if e.scene.settings { 2 } else { 0 })
        .on_press_maybe((!capturing && !e.perf.saving && !display.saving && e.scene.owner.is_none())
            .then_some(M::Scene(crate::SceneAction::Settings))).width(Fill).height(34);
    let tabs: El = if capturing && e.recorder.check.is_none() {
        row![security_tab].into()
    } else if width < 700. {
        column![
            row![tab(performance, false), tab(accessibility_label, true), devices_tab].spacing(3),
            row![security_tab, logs, models, guide].spacing(3),
        ].spacing(3).into()
    } else {
        row![tab(performance, false), tab(accessibility_label, true),
            devices_tab, security_tab, logs, models, guide].spacing(3).into()
    };
    let strip = container(tabs).style(quiet).padding(3)
        .width(if capturing && e.recorder.check.is_none() { 120. } else if stacked { width } else { 752. });
    let header: El = if stacked {
        column![header, strip].width(Fill).into()
    } else { header.push(strip).into() };
    let content_height = if stacked {
        (content_height - if width < 700. { 77. } else { 40. }).max(1.)
    } else { content_height };
    let pending = display.active != display.draft || display.saving || e.perf.saving
        || e.perf.config.as_ref().is_some_and(|c| c.settings != e.perf.draft);
    let page = if e.scene.settings {
        use crate::{SceneAction as A, SceneJob as J};
        use secrecy::ExposeSecret;
        let state = &e.scene;
        // CC-157. Keep opt-in, connection checks and the local estimate
        // separate. Model discovery never grants access to project data.
        let usage = &state.usage;
        let busy = state.owner.is_some();
        let enabled = state.cloud && !busy;
        let fresh = !state.key.expose_secret().is_empty();
        let saved = state.saved_account.is_some();
        let checked = state.verified_model.as_deref() == Some(state.model.trim()) && !fresh;
        let green = iced::color!(0x60e4ba);
        let amber = iced::color!(0xffc67a);
        let (status, accent) = if !state.cloud {
            (if saved {"Off · Key saved"} else {"Off"}, SUB)
        } else if busy {
            ("Checking", CYAN)
        } else if state.connection_error {
            ("Check settings", amber)
        } else if checked {
            ("Model verified", green)
        } else {
            (if saved && !fresh {"Saved key"} else {"On · Not verified"}, CYAN)
        };
        let stacked_card = page_width < 765.;
        let pad = if compact { 14 } else { 24 };
        let field = |t: &Theme, status: w::text_input::Status| {
            let focused = status == w::text_input::Status::Focused;
            let edge = match status {
                w::text_input::Status::Focused => tone(t, CYAN),
                w::text_input::Status::Hovered => tone(t, SUB),
                _ if mono(t) => EDGE,
                _ => LINE,
            };
            w::text_input::Style {
                background: if mono(t) { Color::BLACK } else { iced::color!(0x071927) }.into(),
                border: Border::default().color(edge).width(if focused { 1.6 } else { 1. }).rounded(10),
                icon: tone(t, CYAN), value: tone(t, INK), selection: tone(t, CYAN).scale_alpha(0.32),
                placeholder: tone(t, SUB),
            }
        };
        static BLOSSOM: std::sync::LazyLock<svg::Handle> = std::sync::LazyLock::new(||
            svg::Handle::from_memory(include_bytes!("../../../../assets/brand/openai-blossom-white.svg").as_slice()));
        let mark = svg(BLOSSOM.clone()).width(56).height(56);
        let identity = row![
            container(mark).style(|_|face(Color::BLACK, EDGE, 15., 1.)),
            column![text("OpenAI").size(25), hint("Animation assistant").size(14)].spacing(2).width(Fill)
        ].spacing(15).align_y(Center);
        let mut switch = w::toggler(state.cloud).size(24).style(move |t,s| {
            let mut style = w::toggler::default(t,s);
            style.background = if state.cloud { tone(t,green) } else { iced::color!(0x405971) };
            style.foreground = if state.cloud { DEEP } else { INK };
            style
        });
        if !busy { switch = switch.on_toggle(|on|M::Scene(A::Cloud(on))); }
        let controls = row![
            container(text(status).size(13).style(move |t|w::text::Style{color:Some(tone(t,accent))}))
                .padding([5,11]).style(move |t|face(tone(t,accent).scale_alpha(0.08),tone(t,accent).scale_alpha(0.32),30.,1.)),
            switch,
        ].align_y(Center).spacing(14);
        let header: El = if page_width < 490. {
            column![identity,controls].spacing(12).into()
        } else {
            row![identity,controls].spacing(8).align_y(Center).into()
        };
        let key = text_input(if state.cloud {
            if saved {"••••••••  Saved on this device · Paste to replace"} else {"Paste your OpenAI API key"}
        } else { "Turn on OpenAI to use your key" }, state.key.expose_secret())
            .secure(true).size(14).padding(12).style(field)
            .on_input_maybe(enabled.then_some(|v:String|M::Scene(A::Key(v.into()))));
        let from_model = |v| M::Scene(A::Model(v));
        let model: El = if enabled && let Some(models) = &state.models {
            w::combo_box(models, "Search available models", (!state.model.is_empty()).then_some(&state.model), from_model)
                .on_input(from_model)
                .input_style(field)
                .menu_style(|t| w::overlay::menu::Style{
                    background: if mono(t) { MATTE } else { PANEL }.into(),
                    border: Border::default().width(1.).color(LINE).rounded(9),
                    text_color: tone(t,INK), selected_text_color: tone(t,CYAN),
                    selected_background: tone(t,CYAN).scale_alpha(0.12).into(),
                })
                .icon(w::text_input::Icon{
                    font: <iced::Renderer as iced::advanced::text::Renderer>::ICON_FONT,
                    code_point: <iced::Renderer as iced::advanced::text::Renderer>::ARROW_DOWN_ICON,
                    size:Some(12.into()),
                    spacing:8.,side:w::text_input::Side::Right})
                .width(Fill).size(14.).padding(12).into()
        } else {
            text_input("Enter a model ID or load models", &state.model)
                .on_input_maybe(enabled.then_some(from_model))
                .size(14).padding(12).style(field).into()
        };
        let fetch = M::Scene(A::Start(J::Discover));
        let test = M::Scene(A::Start(J::Test));
        let action = if busy {
            pill("Stop",M::Scene(A::Stop),1)
        } else {
            pill(if fresh {"Test and save key"} else {"Test connection"},test.clone(),2)
                .on_press_maybe((enabled && !state.model.trim().is_empty()).then_some(test))
        };
        let feedback = if !state.cloud {
            if saved {"Your saved key stays on this device. Turn on OpenAI to use it."}
            else {"Turn on OpenAI to add a key."}
        } else if !state.note.is_empty() {
            state.note.as_str()
        } else if checked {
            "Model access verified. Open Graphics → Create animation to write a scene."
        } else if fresh {
            "Choose a Responses model. A successful test saves the key in your system credential store."
        } else {
            if saved {"Your saved key will be used automatically. Test connection to verify access."}
            else {"Load models to search, or enter a model ID. Testing sends no scene data."}
        };
        let credentials = column![
            title("OpenAI API key"),key,
            row![title("Model").width(Fill),
                pill(if state.models.is_some() {"Refresh models"} else {"Load models"},fetch.clone(),1)
                    .on_press_maybe(enabled.then_some(fetch)).width(128).height(30)
            ].align_y(Center).spacing(5),
            model,
            container(text(feedback).size(13).style(move |t|w::text::Style{color:Some(tone(t,
                if state.connection_error {amber} else if checked {green} else {SUB}))}))
                .width(Fill).padding([4,0]),
            action.width(Fill).height(42),
        ].spacing(11).width(Fill);
        // Only total tokens are available to this view. Never treat them
        // as all input or all output, or invent an account spending limit.
        let positive = |v:&str| v.parse::<f64>().ok().filter(|x| x.is_finite() && *x > 0.);
        let limit = positive(&usage.budget);
        let rate = positive(&usage.blended_rate);
        let unreported = usage.drafts > 0 && usage.drafts == usage.missing;
        let cost = rate.filter(|_| !unreported).map(|r|usage.tokens as f64 * r / 1_000_000.);
        let ratio = cost.zip(limit).map(|(c,b)| c/b);
        let progress = ratio.unwrap_or(0.).clamp(0.,1.) as f32;
        let money = match cost {
            _ if usage.drafts == 0 => "$0.00".to_owned(),
            _ if unreported => "Unknown".to_owned(),
            Some(n) if n>0. && n<0.01 => "< $0.01".to_owned(),
            Some(n) => format!("$ {n:.2}"),
            None => "—".to_owned(),
        };
        let percent = match ratio {
            Some(r) if r > 1. => "Over budget".to_owned(),
            Some(r) if r > 0. && r < 0.01 => "<1% used".to_owned(),
            Some(r) => format!("{:.0}% used",(r*100.).floor()),
            None if unreported => "Unavailable".to_owned(),
            None if limit.is_none() => "No budget".to_owned(),
            None => "Set price".to_owned(),
        };
        let meter = if progress>=0.9 { amber } else { CYAN };
        let guidance = if usage.saving {
            "Saving estimate settings…"
        } else if usage.save_failed {
            "Couldn’t save these amounts. Edit either field to retry."
        } else if !usage.budget.is_empty() && limit.is_none() || !usage.blended_rate.is_empty() && rate.is_none() {
            "Use a dollar amount greater than zero."
        } else if usage.missing > 0 {
            "Missing token counts are excluded. See OpenAI for complete usage."
        } else if rate.is_none() || limit.is_none() {
            "Set an average price to estimate costs. Your local budget cannot fund API requests."
        } else {
            "Based on completed drafts this session. This estimate does not limit spending."
        };
        let meter_body = column![
            row![title("Session estimate").width(Fill),
                hint(if unreported { "Usage unknown".into() } else { format!("{} tokens",usage.tokens) })
            ].align_y(Center).spacing(8),
            row![text(money).size(26).width(Fill),hint(percent).style(move |t|w::text::Style{color:Some(tone(t,meter))})].align_y(Center),
            w::progress_bar(0.0..=1.,progress).height(7).style(move |t|w::progress_bar::Style{
                background: if mono(t){EDGE}else{LINE}.into(),bar:tone(t,meter).into(),border:Border::default().rounded(6)
            }),
            row![
                column![hint("Local budget · USD"),text_input("Amount",&usage.budget).size(13).padding(10).style(field)
                    .on_input(|s|M::Scene(A::SessionBudget(s)))].spacing(6).width(Fill),
                column![hint("USD / 1M tokens"),text_input("Avg. price",&usage.blended_rate).size(13).padding(10).style(field)
                    .on_input(|s|M::Scene(A::BlendedRate(s)))].spacing(6).width(Fill)
            ].spacing(10),
            hint(guidance),
            row![pill("API usage ↗", M::OpenAiUsage,1).width(Fill).height(34),
                pill("API billing ↗", M::OpenAiBilling,1).width(Fill).height(34)].spacing(8)
        ].spacing(12);
        let metrics = container(meter_body).style(quiet).padding(if compact{14}else{18});
        let body: El = if stacked_card {
            column![credentials,metrics.width(Fill)].spacing(18).into()
        } else {
            row![credentials,metrics.width(316)].spacing(25).into()
        };
        let card = container(column![
            header,w::horizontal_rule(1),body,w::horizontal_rule(1),
            checkbox("Check vision with a generated image during connection test",state.probe_vision)
                .on_toggle_maybe((!busy).then_some(|v|M::Scene(A::ProbeVision(v)))),
            hint("OpenAI cloud · https://api.openai.com/v1 · Sharing a range requires a model with streamed tool calls. The optional image check may incur API charges. OpenAI bills API usage separately from ChatGPT.")
        ].spacing(18)).width(Fill).max_width(850).padding(pad).style(panel);
        let mut section = column![card].width(Fill).max_width(850).spacing(8);
        {
            let sign = if state.manim_prompt.is_some() { "−" } else { "+" };
            section = section.push(button(row![
                text(sign).size(16).width(13), text("System Prompt for Manim").size(13)
            ].spacing(5).align_y(Center))
                .padding([6, 8])
                .style(|_, _| button::Style {
                    text_color: Color::WHITE.scale_alpha(0.6),
                    ..Default::default()
                })
                .on_press(M::Scene(A::ToggleManimPrompt)));
            if let Some(items) = &state.manim_prompt {
                let markdown = w::markdown::view(
                    items,
                    w::markdown::Settings {
                        h1_size: 16.into(),
                        code_size: 13.into(),
                        ..w::markdown::Settings::with_text_size(14)
                    },
                    w::markdown::Style::from_palette(Theme::Dark.palette()),
                ).map(|_| M::MenuDismiss);
                let mut heading = row![text("ManimGL animation instructions").size(18).width(Fill)]
                    .align_y(Center).spacing(8);
                if state.prompt_copied {
                    heading = heading.push(hint("Copied"));
                }
                heading = heading.push(tooltip(
                    button(glyph("Copy").width(18).height(18))
                        .padding(8).style(|t,s|style(t,1,s))
                        .on_press(M::Scene(A::CopyManimPrompt)),
                    text("Copy full prompt as Markdown").size(12),tooltip::Position::Top
                ).style(quiet));
                section = section.push(container(column![
                    heading,
                    hint("OpenAI receives these instructions with your animation request. They guide the design, timing and chapter structure."),
                    w::horizontal_rule(1),
                    scroll_area(container(markdown).width(Fill).padding(iced::Padding::new(0.).right(15)))
                        .width(Fill).height((content_height * 0.48).clamp(145., 400.))
                ].spacing(10)).padding(pad).width(Fill).style(quiet));
            }
        }
        container(section).center_x(Fill).padding(iced::Padding::new(0.)
            .top(if stacked_card { 6. } else { ((content_height - 520.) * 0.42).max(4.) })).into()
    } else if e.guide {
        let narrow = page_width < 925.;
        let names = ["macOS", "Windows", "Linux"];
        let current = if cfg!(target_os = "macos") { 0 } else if cfg!(windows) { 1 } else { 2 };
        let lane = (page_width * 0.165).clamp(169., 230.);
        let platform = |index: usize| text(names[index]).size(13).style(move |t| w::text::Style {
            color: Some(tone(t, if current == index { CYAN } else { INK })),
        });
        let intro = column![
            text("How-to Guide").size(if compact { 22 } else { 28 }),
            text("Your platform’s keys are highlighted. Use the arrow icons to find controls. Edit bindings in File → Keyboard shortcuts.")
                .size(14),
        ].spacing(5).width(Fill);
        let hero = row![
            container(glyph("Keys").width(38).height(38)).center_x(60).center_y(60)
                .style(|t| surface(t, blend(iced::color!(0x674aff), iced::color!(0x0684cb)), CYAN, 17., 1., true)),
            intro,
        ].align_y(Center).spacing(18);
        let mut list = column![
            container(hero).width(Fill).padding([19, 22]).style(|t|
                surface(t, blend(iced::color!(0x272c62), iced::color!(0x093d52)), LINE, 16., 1., true))
        ].spacing(4);
        let save_as = matches!(e.shortcut_action(
            iced::keyboard::Key::Character("s".into()),
            iced::keyboard::Modifiers::COMMAND | iced::keyboard::Modifiers::SHIFT,
        ), Some(M::SaveAs));
        list=list.push(text_input(tr("Search commands"),&e.command_query).padding(10).on_input(M::CommandQuery));
        let mut hits=std::collections::HashSet::new();
        if !e.command_query.trim().is_empty(){
            use creator_contracts::domain::{Shortcut,Rect,Point};
            let bindings=SHORTCUTS.iter().flat_map(|(group,rows)| rows.iter().map(move |&(id,key,_,label,_)|
                Shortcut{command:label.into(),scope:group.to_string(),keys:vec![if id=="save-as" && !save_as {String::new()} else {e.shortcuts.get(id).map_or(key,String::as_str).into()}]})).collect::<Vec<_>>();
            if let Ok(layout)=creator_ui::cc_049::arrange_workspace(&Default::default(),
                Rect{origin:Point{x:0.,y:0.},width:size.width.max(280.),height:size.height.max(160.)},1.,display.active.divider.map(f32::from))
                && let Ok(matches)=creator_ui::cc_062::search_workspace_commands(&Default::default(),&layout,&e.command_query,&bindings){
                hits.extend(matches.into_iter().map(|m|m.command));
            }
            let filter=e.command_query.trim().to_lowercase();
            hits.extend(SHORTCUTS.iter().flat_map(|(_,rows)|rows.iter())
                .filter(|r|translate(r.3).to_lowercase().contains(&filter)).map(|r|r.3.to_owned()));
            if hits.is_empty(){list=list.push(hint(tr("No matches")));}
        }
        let show=|label:&str|e.command_query.trim().is_empty() || hits.contains(label);
        for &(group, commands) in SHORTCUTS {
            if !commands.iter().any(|c|show(c.3)){continue;}
            let mut heading = row![
                text("Control").size(13).width(82).align_x(Center)
                    .style(|t| w::text::Style { color: Some(tone(t, CYAN)) }),
                text(group).size(17).width(Fill).style(|t| w::text::Style { color: Some(tone(t, CYAN)) })
            ].spacing(14).align_y(Center);
            if !narrow {
                for i in 0..3 { heading = heading.push(container(platform(i)).center_x(lane)); }
            }
            list = list.push(container(heading)
                .padding(iced::Padding::from([9, 16]).top(18)).width(Fill));
            for (row_index, &(id, default, icon, label, description)) in commands.iter().enumerate() {
                if !show(label){continue;}
                let mut compact_keys = column![].spacing(5);
                let binding = if id == "save-as" && !save_as { "" }
                    else { e.shortcuts.get(id).map_or(default, String::as_str) };
                let mut columns = row![].spacing(14).align_y(Center);
                let mut local_keys = String::new();
                for i in 0..3 {
                    let mac = i == 0;
                    let active = i == current;
                    let mut keys = row![].align_y(Center).spacing(4);
                    if mac && matches!(id, "file" | "help") {
                        keys = keys.push(hint("—"));
                    } else if binding.is_empty() {
                        if active { local_keys = "Unassigned".into(); }
                        keys = keys.push(hint("Unassigned"));
                    } else {
                        let choices = if e.shortcuts.contains_key(id) { 1 } else { 2 };
                        for (n, chord) in binding.splitn(choices, '|').enumerate() {
                            if n > 0 {
                                keys = keys.push(hint("or"));
                                if active { local_keys.push_str(" or "); }
                            }
                            for (part, token) in chord.split('+').enumerate() {
                                let key = match token.trim().to_ascii_lowercase().as_str() {
                                    "ctrl" | "cmd" | "command" | "control" | "meta" | "primary" | "mod" =>
                                        if mac { "Cmd" } else { "Ctrl" },
                                    "alt" | "option" => if mac { "Option" } else { "Alt" },
                                    "shift" => "Shift", "comma" => ",",
                                    "enter" if mac => "Return",
                                    "backspace" if mac => "Delete",
                                    "delete" if mac => "Fwd Del",
                                    _ => token.trim(),
                                };
                                if active {
                                    if part > 0 { local_keys.push_str(" + "); }
                                    local_keys.push_str(key);
                                }
                                // The second arrow shares the modifier shown to its left.
                                if n > 0 && part == 0 && chord.contains('+') { continue; }
                                let cap = container(text(key.to_owned()).size(12))
                                    .padding([5, 7]).style(move |t| {
                                        let mut c = surface(t,
                                            if active { iced::color!(0x104059) } else { iced::color!(0x0a1a2a) },
                                            if active { CYAN } else { iced::color!(0x42617e) }, 6., 1., true);
                                        c.text_color = Some(tone(t, if active { CYAN } else { INK }));
                                        c
                                    });
                                keys = keys.push(cap);
                            }
                        }
                    }
                    if narrow {
                        compact_keys = compact_keys.push(row![platform(i).width(82), keys].align_y(Center));
                    } else {
                        columns = columns.push(container(keys).center_x(lane));
                    }
                }
                let link: El = if id.starts_with("gesture-") {
                    container(glyph(icon).width(22).height(22)).center_x(82).center_y(43).into()
                } else {
                    let show = M::RevealShortcut(id, local_keys);
                    let control = button(container(row![
                        glyph(icon).width(22).height(22),
                        glyph("Go to").width(17).height(17).style(|t, _| svg::Style {
                            color: Some(tone(t, CYAN)),
                        }),
                    ].spacing(12).align_y(Center)).center_x(82).center_y(43)).padding(0)
                        .style(|t, status| {
                            let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
                            let mut b = style(t, if hot { 2 } else { 1 }, status);
                            b.border = Border::default().rounded(13).width(1)
                                .color(tone(t, if hot { CYAN } else { iced::color!(0x2881a4) }));
                            b
                        }).on_press_maybe((!pending).then_some(show));
                    tooltip(control, text(if pending {
                        "Apply or cancel changes before leaving Settings.".to_owned()
                    } else { format!("Show {label} in the editor") }).size(12),
                        tooltip::Position::Right).style(panel).gap(6).into()
                };
                let title = column![text(label).size(16), hint(description).size(13)]
                    .spacing(4).width(Fill);
                let mut line = row![link, title].spacing(14).align_y(Center).width(Fill);
                if !narrow { line = line.push(columns); }
                let body = if narrow { column![line, compact_keys].spacing(12) } else { column![line] };
                list = list.push(container(body).padding([14, 16]).width(Fill)
                    .style(move |t| surface(t,
                        if row_index % 2 == 0 { iced::color!(0x112a40) } else { iced::color!(0x0d2134) },
                        LINE, 10., 0., row_index % 2 == 0)));
            }
        }
        list.into()
    } else if devices {
        use creator_ipc::capture::{Backdrop as B, Check, Control, Update};
        let r = &e.recorder;
        let t = r.defaults.tuning;
        let tune = |v| M::Record(Record::Tune(v));
        let choose = |list: &[(String, String)], index: usize| {
            let labels: Vec<_> = list
                .iter()
                .enumerate()
                .map(|(i, (_, v))| format!("{}. {v}", i + 1))
                .collect();
            let current = labels.get(r.selected[index]).cloned();
            w::pick_list(labels, current, move |label: String| {
                let i = label
                    .split('.')
                    .next()
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(1);
                M::Record(Record::Select(index, i.saturating_sub(1)))
            })
            .placeholder(translate("No device detected"))
            .text_shaping(iced::advanced::text::Shaping::Advanced)
            .text_size(13)
            .padding(9)
            .width(Fill)
        };
        let check = |kind, label, available| {
            let stop = r.check == Some(kind);
            let msg = if stop {
                M::Record(Record::Command(Control::Cancel))
            } else {
                M::Record(Record::Test(kind))
            };
            pill(
                if stop { "Stop test" } else { label },
                msg.clone(),
                if stop { 1 } else { 2 },
            )
            .on_press_maybe(
                (stop || (!capturing && !r.scanning && available && !r.saving)).then_some(msg),
            )
            .width(Fill)
        };
        let toggle = |label: &'static str, on: bool, v| {
            row![
                text(label).size(14).width(Fill),
                w::toggler(on)
                    .size(21)
                    .on_toggle(move |_| M::Record(Record::Tune(v)))
            ]
            .align_y(Center)
        };
        let mut sound = column![title("Microphone")].spacing(11);
        if r.allowed[0] {
            sound = sound.push(choose(&r.sources.microphones, 1)).push(check(
                Check::Mic,
                "Record 10 seconds and listen",
                !r.sources.microphones.is_empty(),
            ));
            if r.mic_test.as_ref().is_some_and(|v| v.get().is_some()) {
                sound = sound.push(check(Check::Replay, "Replay mic test", true));
            }
        } else {
            sound = sound
                .push(pill("Allow microphone", M::Record(Record::Access(0, true)), 1).width(Fill));
        }
        if let Some(Update::Checking {
            message,
            clipped,
            levels,
        }) = &r.status
            && matches!(r.check, Some(Check::Mic | Check::Replay | Check::Speaker))
        {
            let peak = r.peaks[0];
            sound = sound.push(hint(message));
            if !levels.is_empty() {
                let mut wave = row![].spacing(2).height(48).align_y(Center);
                for v in levels {
                    wave = wave.push(
                        container(Space::new(Fill, (v.sqrt() * 48.).clamp(2., 48.)))
                            .width(Fill)
                            .style(|th| container::Style::default().background(tone(th, CYAN))),
                    );
                }
                sound = sound.push(wave).push(hint(format!(
                    "Input peak   {:.1} dBFS",
                    20. * peak.max(0.00001).log10()
                )));
            }
            if *clipped {
                sound = sound.push(
                    text("Clipping detected. Lower the device input level.")
                        .size(14)
                        .color(iced::color!(0xff936a)),
                );
            }
        }
        let mut quiet = t;
        quiet.noise_reduction = 0;
        quiet.low_cut = false;
        quiet.level_voice = false;
        quiet.limit = false;
        quiet.gain_db = 0;
        let mut voice = quiet;
        voice.low_cut = true;
        voice.level_voice = true;
        voice.limit = true;
        voice.noise_reduction = 70;
        let mut show = voice;
        show.noise_reduction = 95;
        sound=sound.push(hint("Voice processing"))
            .push(row![pill("Bypass",tune(quiet),if t==quiet{2}else{1}).width(Fill),
                pill("Speech",tune(voice),if t==voice{2}else{1}).width(Fill),
                pill("Noisy room",tune(show),if t==show{2}else{1}).width(Fill)].spacing(5))
            .push(hint(format!("Noise suppression   {}%",t.noise_reduction)))
            .push(w::slider(0..=100,t.noise_reduction,move |v|{let mut n=t;n.noise_reduction=v;tune(n)}))
            .push(hint(format!("Mic gain   {:+} dB",t.gain_db)))
            .push(w::slider(-18..=12,t.gain_db,move|v|{let mut n=t;n.gain_db=v;tune(n)}))
            .push(toggle("Reduce low rumble",t.low_cut,creator_ipc::capture::Tuning{low_cut:!t.low_cut,..t}))
            .push(toggle("Level narration",t.level_voice,creator_ipc::capture::Tuning{level_voice:!t.level_voice,..t}))
            .push(toggle("Limit loud peaks",t.limit,creator_ipc::capture::Tuning{limit:!t.limit,..t}))
            .push(hint("For crowds, keep the mic close. High suppression may soften speech. Compare using headphones."))
            .push(title("Speakers"))
            .push(choose(&r.sources.speakers,4))
            .push(hint(format!("Test volume   {}%",r.defaults.volume)))
            .push(w::slider(0..=100,r.defaults.volume,|v|M::Record(Record::Volume(v))))
            .push(check(Check::Speaker,"Test left and right",true));
        let mut camera = column![title("Webcam")].spacing(11);
        if r.allowed[2] {
            camera = camera.push(choose(&r.sources.cameras, 3)).push(check(
                Check::Camera,
                "Preview camera",
                !r.sources.cameras.is_empty(),
            ));
        } else {
            camera = camera
                .push(pill("Allow webcam", M::Record(Record::Access(2, true)), 1).width(Fill));
        }
        let preview: El<'_> = if let Some(img) = &r.image {
            w::image(img.clone())
                .width(Fill)
                .height(Fill)
                .content_fit(iced::ContentFit::Contain)
                .into()
        } else {
            container(
                column![
                    glyph("Video"),
                    hint(if r.check == Some(Check::Camera) {
                        "Connecting to webcam…"
                    } else {
                        "Start preview to check framing"
                    })
                ]
                .align_x(Center)
                .spacing(9),
            )
            .center_x(Fill)
            .center_y(Fill)
            .into()
        };
        camera = camera.push(
            container(preview)
                .style(super::quiet)
                .padding(8)
                .height((page_width * 0.21).clamp(148., 260.))
                .width(Fill),
        );
        if let Some(Update::Checking { message, .. }) = &r.status
            && r.check == Some(Check::Camera)
        {
            camera = camera.push(hint(message));
        }
        camera = camera
            .push(
                row![
                    pill(
                        "Mirror",
                        tune(creator_ipc::capture::Tuning {
                            mirror: !t.mirror,
                            ..t
                        }),
                        if t.mirror { 2 } else { 1 }
                    )
                    .width(Fill),
                    pill(
                        "Preview grid",
                        tune(creator_ipc::capture::Tuning { grid: !t.grid, ..t }),
                        if t.grid { 2 } else { 1 }
                    )
                    .width(Fill)
                ]
                .spacing(7),
            )
            .push(hint(format!("Brightness   {:+}", t.brightness)))
            .push(w::slider(-40..=40, t.brightness, move |v| {
                let mut n = t;
                n.brightness = v;
                tune(n)
            }))
            .push(hint(format!("Contrast   {}%", 100 + t.contrast)))
            .push(w::slider(-40..=40, t.contrast, move |v| {
                let mut n = t;
                n.contrast = v;
                tune(n)
            }))
            .push(title("Picture-in-picture background"));
        for choices in [
            [
                ("Original", B::Original),
                ("Blur", B::Blur),
                ("Aurora", B::Aurora),
            ],
            [
                ("Dusk", B::Dusk),
                ("Slate", B::Slate),
                ("My image", B::Image),
            ],
        ] {
            let mut buttons = row![].spacing(6);
            for (name, bg) in choices {
                let msg = if bg == B::Image && r.defaults.brand.is_none() {
                    M::Record(Record::Brand)
                } else {
                    tune(creator_ipc::capture::Tuning { backdrop: bg, ..t })
                };
                buttons =
                    buttons.push(pill(name, msg, if t.backdrop == bg { 2 } else { 1 }).width(Fill));
            }
            camera = camera.push(buttons);
        }
        // Keep recognizable thumbnails and label the selected scene even
        // when the camera is off. Only the background is cropped to fit.
        let per_row = if width < 490. { 2 } else { 5 };
        for group in SCENE_TILES.chunks(per_row) {
            let mut tiles = row![].spacing(6);
            for (scene, name, handle) in group {
                let bg = B::Scene(*scene);
                let selected = t.backdrop == bg;
                let content = column![
                    w::image(handle.clone())
                        .width(Fill)
                        .height(54)
                        .content_fit(iced::ContentFit::Contain),
                    text(*name).size(12).width(Fill).align_x(Center),
                ]
                .spacing(4);
                let tile = button(content)
                    .padding(5)
                    .width(Fill)
                    .on_press(tune(creator_ipc::capture::Tuning { backdrop: bg, ..t }))
                    .style(move |theme, status| {
                        let mut paint = style(theme, if selected { 2 } else { 1 }, status);
                        paint.border.radius = 8.0.into();
                        paint
                    });
                tiles = tiles.push(tile);
            }
            camera = camera.push(tiles);
        }
        let can_edit = !capturing && !r.saving && !r.loading_backgrounds;
        camera = camera.push(title("My backgrounds"));
        if r.loading_backgrounds {
            camera = camera.push(hint("Loading saved images…"));
        }
        for group in r.backgrounds.chunks(per_row) {
            let mut tiles = row![].spacing(6);
            for (key, name, handle) in group {
                let selected = t.backdrop == B::Image && r.defaults.brand.as_ref() == Some(key);
                let short = if name.chars().count() > 12 {
                    format!("{}…", name.chars().take(11).collect::<String>())
                } else {
                    name.clone()
                };
                let tile = button(column![
                    w::image(handle.clone()).width(Fill).height(54).content_fit(iced::ContentFit::Contain),
                    text(short).size(12).width(Fill).align_x(Center),
                ].spacing(4))
                    .padding(5)
                    .width(Fill)
                    .on_press_maybe(can_edit.then(|| M::Record(Record::SelectBackground(key.clone()))))
                    .style(move |theme, status| {
                        let mut paint = style(theme, if selected { 2 } else { 1 }, status);
                        paint.border.radius = 8.0.into();
                        paint
                    });
                tiles = tiles.push(tile);
            }
            for _ in group.len()..per_row {
                tiles = tiles.push(w::Space::with_width(Fill));
            }
            camera = camera.push(tiles);
        }
        if t.backdrop == B::Image && let Some((_, name, _)) = r.backgrounds.iter()
            .find(|v| Some(&v.0) == r.defaults.brand.as_ref()) {
            let changed = can_edit && !r.background_name.trim().is_empty() && r.background_name.trim() != name;
            camera = camera.push(row![
                w::text_input("Background name", &r.background_name)
                    .on_input_maybe(can_edit.then_some(|v| M::Record(Record::BackgroundName(v))))
                    .on_submit_maybe(changed.then_some(M::Record(Record::RenameBackground)))
                    .padding(9).size(14).width(Fill),
                pill("Save name", M::Record(Record::RenameBackground), 1)
                    .on_press_maybe(changed.then_some(M::Record(Record::RenameBackground))).width(112)
            ].spacing(8).align_y(Center));
        }
        camera = camera.push(pill("Add image…", M::Record(Record::Brand), 1).width(Fill)
            .on_press_maybe(can_edit.then_some(M::Record(Record::Brand))))
            .push(hint(if capturing { "Stop the test to change saved images." }
                else { "Images and names stay on this device. Save defaults to keep your selection." }))
            .push(hint("The selected effect is part of the recording. Raw webcam and mic files stay local."));
        let left = container(sound).style(panel).width(Fill).padding(18);
        let right = container(camera).style(panel).width(Fill).padding(18);
        let cards: El<'_> = if width < 865. {
            column![left, right].spacing(16).into()
        } else {
            row![left, right].spacing(18).into()
        };
        let body=column![row![text("Audio and video").size(25).width(Fill),
            pill("Refresh devices",M::Record(Record::Refresh),1).width(155)
                .on_press_maybe((!capturing && !r.scanning).then_some(M::Record(Record::Refresh)))].align_y(Center),
            hint("Adjustments apply to new recordings across all projects. Save defaults to keep them after restart.")].spacing(12);

        container(body.push(cards).max_width(1160.))
            .center_x(Fill)
            .into()
    } else if security {
        let mut page = column![
            text("Recording access").size(26),
            hint("These permissions apply only to this app session. Your operating system may also ask for permission."),
            hint("Choose your changes, then apply them with one PIN. Blocking an active input ends its preview or stops and saves the recording.")
        ].spacing(14).max_width(730.);
        for (i, name) in [
            (3, "Screen recording"),
            (0, "Microphone"),
            (2, "Webcam"),
            (1, "Computer audio"),
        ] {
            let allowed = e.recorder.allowed[i];
            let proposed = e.recorder.proposed[i];
            let switch = w::toggler(proposed)
                .size(23)
                .on_toggle(move |on| M::Record(Record::Access(i, on)));
            let status = match (allowed, proposed) {
                (true, true) => "Allowed",
                (false, false) => "Blocked",
                (true, false) => "Allowed → Block",
                (false, true) => "Blocked → Allow",
            };
            page = page.push(
                container(
                    row![text(name).size(16).width(Fill), hint(status), switch]
                        .align_y(Center)
                        .spacing(14),
                )
                .padding(16)
                .style(panel),
            );
        }
        if capturing && e.recorder.check.is_none() {
            page = page.push(hint("Return to Record for preview and recording controls."));
        }
        container(page).center_x(Fill).into()
    } else if reading {
        accessibility(e, page_width)
    } else {
        performance_page(e, page_width, content_height)
    };
    let note = if reading { &display.note } else { &e.perf.note };
    let mut content = column![page].width(page_width).spacing(gap);
    if !e.scene.settings && !e.guide && !devices && !security && !note.is_empty() {
        content = content.push(text(note.clone()).size(13).style(|t| w::text::Style {
            color: Some(tone(t, iced::color!(0xffc96b))),
        }));
    }
    let pages = scroll_area(content.padding(iced::Padding::new(0.).bottom(gap)))
        .id(scrollable::Id::new("settings-content"))
        .width(Fill)
        .height(Fill);
    let mut footer = row![
        pill(
            "Defaults",
            if reading {
                M::Appearance(Action::Defaults)
            } else {
                M::Performance(Perf::Defaults)
            },
            0
        )
        .width(if compact { 76 } else { 100 })
        .height(38)
    ]
    .spacing(if compact { 5 } else { 11 })
    .align_y(Center);
    if !reading {
        footer = footer.push(
            pill(
                if compact { "Detect" } else { "Detect again" },
                M::Performance(Perf::Refresh),
                1,
            )
            .width(if compact { 68 } else { 124 })
            .height(38),
        );
    }
    let cancel = if reading || !first {
        "Cancel"
    } else if compact {
        "Skip"
    } else {
        "Skip for now"
    };
    let saving = if reading {
        display.saving
    } else {
        e.perf.saving
    };
    let apply = if saving {
        "Saving…"
    } else if compact {
        "Apply"
    } else if first && !reading {
        "Apply and continue"
    } else {
        "Apply changes"
    };
    footer = footer
        .push(horizontal_space())
        .push(
            pill(
                cancel,
                if reading {
                    M::Appearance(Action::Cancel)
                } else {
                    M::Performance(Perf::Close)
                },
                1,
            )
            .width(if compact { 73 } else { 128 })
            .height(39),
        )
        .push(
            pill(
                apply,
                if reading {
                    M::Appearance(Action::Apply)
                } else {
                    M::Performance(Perf::Apply)
                },
                2,
            )
            .width(if compact { 83 } else { 189 })
            .height(39),
        );
    if e.scene.settings {
        footer = row![
            horizontal_space(),
            if pending {
                pill(
                    "Review settings",
                    M::Appearance(Action::Tab(display.draft != display.active)),
                    1,
                )
                .width(170)
            } else {
                pill(tr("Back to editor"), M::Performance(Perf::Close), 2).width(150)
            }
        ]
        .align_y(Center);
    } else if e.guide {
        footer = if pending {
            row![hint("Apply or cancel your changes before opening the editor.").width(Fill),
                pill("Review settings", M::Appearance(Action::Tab(display.draft != display.active)), 1)
                    .width(142).height(39)].align_y(Center)
        } else {
            row![horizontal_space(),
                pill("Edit shortcuts", M::MenuCommand(Box::new(M::ShortcutOpen)), 1).width(140).height(39),
                pill(tr("Back to editor"), M::Performance(Perf::Close), 2).width(145).height(39)]
                .spacing(10).align_y(Center)
        };
    } else if devices {
        footer = row![
            text(e.recorder.note.clone()).size(13).width(Fill),
            pill(
                if capturing { "Stop test" } else { "Done" },
                M::Performance(Perf::Close),
                1
            )
            .width(125)
            .height(39),
            pill(
                if e.recorder.saving {
                    "Saving…"
                } else if e.recorder.saved.as_ref() == Some(&e.recorder.defaults) {
                    "Defaults saved"
                } else {
                    "Save defaults"
                },
                M::Record(Record::Save),
                2
            )
            .on_press_maybe((!e.recorder.saving).then_some(M::Record(Record::Save)))
            .width(166)
            .height(39)
        ]
        .align_y(Center)
        .spacing(9);
    } else if security {
        footer = row![
            horizontal_space(),
            pill(
                if e.recorder.check.is_some() {
                    "Stop test"
                } else if capturing {
                    "Return to Record"
                } else {
                    "Done"
                },
                M::Performance(Perf::Close),
                1
            )
            .width(if compact { 100 } else { 165 })
            .height(39),
            pill("Apply access rights", M::Record(Record::ApplyAccess), 2)
                .on_press_maybe(
                    (e.recorder.allowed != e.recorder.proposed)
                        .then_some(M::Record(Record::ApplyAccess))
                )
                .width(if compact { 154 } else { 198 })
                .height(39)
        ]
        .spacing(9);
    }
    container(
        column![header, pages, footer]
            .width(width)
            .spacing(gap)
            .padding(iced::Padding::new(0.).bottom(gap))
            .height(Fill),
    )
    .center_x(Fill)
    .height(Fill)
    .style(|t| {
        surface(
            t,
            blend(iced::color!(0x102a41), iced::color!(0x071521)),
            DEEP,
            0.,
            0.,
            false,
        )
    })
    .into()
}

/// Preview the draft in place. The slider and its hit area remain stationary
/// while dragging. Apply changes the native scale for all screens together.
fn accessibility(e: &Editor, width: f32) -> El<'static> {
    if !e.appearance.ready {
        return hint("Loading display settings…").into();
    }
    let prefs = e.appearance.draft;
    let large = width >= 828.;
    let gap = (width * 0.018).clamp(12., 25.);
    let pad = (width * 0.021).clamp(14., 26.);
    let card = if large { (width - gap) * 0.5 } else { width };
    let inside = card - 2. * pad;
    let percent = prefs.font_percent;
    let sample_scale = percent as f32 / e.appearance.active.font_percent as f32;
    let adjust = |label, value| {
        pill(label, M::Appearance(Action::Size(value)), 1)
            .height(34)
            .width(36)
    };
    // CC-56.04 / CC-49.05. Fine-tune by one point. Keep five-point slider steps.
    let size_heading = row![
        text("Font size").size(19),
        horizontal_space(),
        adjust("−", percent.saturating_sub(1)),
        text(format!("{percent}%"))
            .size(16)
            .width(59)
            .align_x(Center)
            .style(|t| w::text::Style {
                color: Some(tone(t, CYAN))
            }),
        adjust("+", percent.saturating_add(1))
    ]
    .spacing(5)
    .align_y(Center);
    let scale = w::slider(MIN_FONT_PERCENT..=MAX_FONT_PERCENT, percent, |pct| {
        M::Appearance(Action::Size(pct))
    })
    .step(5u16)
    .width(Fill)
    .height(31)
    .style(|t, s| {
        let mut value = w::slider::default(t, s);
        let ink = tone(t, CYAN);
        value.rail.backgrounds = (
            ink.into(),
            if t.palette().primary == RED {
                RED_EDGE
            } else if mono(t) {
                EDGE
            } else {
                iced::color!(0x2b4c64)
            }
            .into(),
        );
        value.rail.width = 5.;
        value.handle.shape = w::slider::HandleShape::Circle { radius: 9. };
        value.handle.background = if t.palette().primary == RED {
            RED_INK
        } else {
            Color::WHITE
        }
        .into();
        value.handle.border_width = 2.;
        value.handle.border_color = ink;
        value
    });
    let preview = container(
        column![
            text("Aa").size(32. * sample_scale),
            text("Timeline").size(15. * sample_scale),
            text("Select a moment to edit.")
                .size(12.5 * sample_scale)
                .style(|t| w::text::Style {
                    color: Some(tone(t, SUB))
                })
        ]
        .spacing(6)
        .align_x(Center)
        .width(Fill),
    )
    .padding(16)
    .center_x(Fill)
    .style(quiet);
    let text_card = container(
        column![
            size_heading,
            hint("Text and controls scale together across the app."),
            column![
                scale,
                row![
                    hint(format!("{MIN_FONT_PERCENT}%")),
                    horizontal_space(),
                    hint(format!("{MAX_FONT_PERCENT}%"))
                ]
            ]
            .spacing(2),
            preview,
            checkbox("Always reduce motion", prefs.reduce_motion)
                .on_toggle(|enabled| M::Appearance(Action::ReduceMotion(enabled))),
            hint(if e.appearance.force_reduced {
                "Reduced motion is on for this launch."
            } else if e.appearance.host_reduced {
                "Your system has reduced motion turned on."
            } else {
                "Leave unchecked to follow your system. This only affects editor animations."
            })
        ]
        .spacing(16),
    )
    .padding(pad)
    .width(card)
    .style(panel);
    let theme_choice = |name: &'static str, ultra_dark: bool, red_light: bool| {
        let selected = (prefs.ultra_dark, prefs.red_light) == (ultra_dark, red_light);
        let surface = if red_light {
            SLATE
        } else if ultra_dark {
            Color::BLACK
        } else {
            PANEL
        };
        let outline = if red_light {
            RED
        } else if ultra_dark {
            iced::color!(0x666666)
        } else {
            iced::color!(0x3e789e)
        };
        let sample = container(Space::new(17., 17.)).style(move |_| face(surface, outline, 5., 1.));
        let mut content = row![sample, text(name).size(13)].spacing(7).align_y(Center);
        if selected {
            content = content.push(glyph("Check").width(14).height(14));
        }
        button(container(content).center_x(Fill).center_y(Fill))
            .width(Fill)
            .height(43)
            .padding(1)
            .style(move |t, s| style(t, if selected { 2 } else { 1 }, s))
            .on_press(M::Appearance(Action::Theme {
                ultra_dark,
                red_light,
            }))
    };
    let choices = [
        theme_choice("Navy", false, false),
        theme_choice("Ultra dark", true, false),
        theme_choice("Red light", false, true),
    ]
    .map(Element::from);
    let choices: El<'static> = if inside >= 426. {
        w::Row::with_children(choices).spacing(8).into()
    } else {
        w::Column::with_children(choices).spacing(8).into()
    };
    let mut contrast = column![
        text("Appearance").size(19),
        hint("Choose the background for the editor and settings."),
        choices
    ]
    .spacing(17);
    if prefs.red_light {
        contrast = contrast.push(container(column![
            title("Red light"),
            hint("Black and slate panels with subtle red highlights. Video colors stay unchanged.")
        ].spacing(8)).width(Fill).padding(16).style(quiet));
    } else if prefs.ultra_dark {
        contrast = contrast
            .push(title("Text color"))
            .push(hint("Choose the shade that feels easiest to read."));
        let choice = |ink: Ink| {
            let selected = prefs.ink == ink;
            let chip = container(Space::new(16., 16.))
                .style(move |_| face(ink.color(), ink.color(), 8., 0.));
            let mut label = row![chip, text(ink.hex()).size(12.5), horizontal_space()]
                .spacing(6)
                .align_y(Center);
            if selected {
                label = label.push(glyph("Check").width(15).height(15));
            }
            button(label)
                .padding([11, 10])
                .width(Fill)
                .style(move |t, s| {
                    let mut a = style(t, if selected { 2 } else { 1 }, s);
                    a.border = a.border.rounded(10);
                    a
                })
                .on_press(M::Appearance(Action::Text(ink)))
        };
        if inside >= 286. {
            for pair in Ink::ALL.chunks_exact(2) {
                contrast = contrast.push(row![choice(pair[0]), choice(pair[1])].spacing(9));
            }
        } else {
            for ink in Ink::ALL {
                contrast = contrast.push(choice(ink));
            }
        }
    }
    // CC-49 / CC-56 / CC-57. Use the actual available width after UI
    // scaling. Keep both selectors and display actions under Appearance.
    let language = column![
        text(e.appearance.catalog.as_ref().and_then(|c| c.entries.iter().find(|(key,_)|key=="Interface language"))
            .map_or("Interface language".to_owned(), |v| v.1.clone())).size(14),
        w::button(row![text(creator_ui::cc_057::LABELS.get(prefs.language as usize)
            .copied().unwrap_or("English")).shaping(iced::advanced::text::Shaping::Advanced).size(14).width(Fill),
            text(if e.language_menu {"−"} else {"+"}).size(14)])
            .on_press(M::LanguageMenu).width(Fill).padding(8).style(w::button::secondary),
        if e.language_menu {
            let mut choices=w::Column::new().width(Fill);
            for (i,name) in creator_ui::cc_057::LABELS.iter().enumerate(){
                choices=choices.push(w::button(text(*name).shaping(iced::advanced::text::Shaping::Advanced).size(14))
                    .width(Fill).padding(8).on_press(M::Appearance(Action::Language(i as u8)))
                    .style(if i==prefs.language as usize {w::button::primary} else {w::button::secondary}));
            }
            w::Column::new().push(w::scrollable(choices.padding([0,10])).height(306.))
        } else {w::Column::new()},
        hint("Choose the caption language separately in Captions.")
    ].spacing(7).width(Fill);
    let layout = column![
        text("Workspace layout").size(14),
        pick_list(["Simple", "Detailed"],
            Some(if prefs.detailed[[1024.,1600.].partition_point(|w|*w<=e.window_size.width)] {"Detailed"} else {"Simple"}),
            |mode| M::Appearance(Action::Detailed(mode=="Detailed")))
            .width(Fill).text_size(14).padding(8),
        hint("Detailed adds search in Tools. Layout and divider positions are saved per display and window size.")
    ].spacing(7).width(Fill);
    let viewer = column![
        checkbox("Show viewer on a second display", prefs.secondary)
            .size(17).text_size(14).spacing(8)
            .on_toggle_maybe(e.appearance.output.map(|_| |on| M::Appearance(Action::SecondViewer(on)))),
        hint(if e.appearance.output.is_some() {"The second viewer shares playback and closes during recording."}
            else {"Connect another display to use the second viewer."})
    ].spacing(7).width(Fill);
    let reset = button(text(e.appearance.catalog.as_ref().and_then(|c| c.entries.iter().find(|(key,_)|key=="Reset workspace"))
        .map_or("Reset workspace".to_owned(), |v| v.1.clone())).size(13))
        .padding([9, 12]).style(|t, status| style(t, 1, status))
        .on_press(M::Appearance(Action::ResetWorkspace));
    contrast = contrast.push(w::horizontal_rule(1));
    if inside >= 330. {
        contrast = contrast.push(row![language, layout].spacing(14))
            .push(row![viewer, reset].spacing(14).align_y(Center));
    } else {
        contrast = contrast.push(language).push(layout).push(viewer).push(reset);
    }
    let color_card = container(contrast).padding(pad).width(card).style(panel);
    let mut page = column![
        text("Accessibility").size((width * 0.028).clamp(24., 32.)),
        hint("Adjust text, appearance and workspace settings on this device. Your videos stay unchanged."),
        Space::with_height(3.)
    ].spacing(10).width(width);
    if large {
        page = page.push(row![text_card, color_card].spacing(gap));
    } else {
        page = page.push(text_card).push(color_card);
    }
    page.into()
}
