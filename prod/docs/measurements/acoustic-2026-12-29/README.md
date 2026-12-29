# CC-81, CC-89, CC-118 and CC-119 · Linux editor review

## Selection and transitions

In Select range, drag the yellow region horizontally. Both ends move together
on the same row. Hold Shift to draw a replacement. A move from x=575 to
x=665 on the existing nine-second timing fixture translated the 2.89 s
highlight by about 0.67 s. The clip and playhead remained at zero.

The native gallery applied Fade, Dissolve, Luminance and Picture Arrange.
The sticky heading shows the applied style or the reason a range cannot
be used. Applying across an invalid cut must leave the time selection
available for correction. A transition review uses the outgoing original
and skips the competing single-frame seek during sequence reset.

During integration the saved mix caused FFmpeg to reject the audio
connection to concat with an unknown channel layout. The journal contained
the transition even when playback failed. Explicit stereo float negotiation
restored playback with the mix in place. This reproduces one failure and
does not establish the cause in a different project.

## Picture Arrange throughput

Same Linux host, CPU backend, 720p60, three threads per input, four filter
workers, direct reads, isolated display and unflushed cache as the
[earlier review](../CC-89/transition-and-voice-review.md). Reused its
launch command, original fixture and selection [61488,207213). Working
tree based on 89dea1cf8bdfbc3850dd5979ed40d26770afac01. Built with
`cargo build --locked --offline --profile preview -p creator-desktop`.
Measured preview SHA-256 b2168d165fee92c6d892955a334b922e09597c059e7ee50b4d644b0b03d058df
before the final selection and chart changes. The updated runs also
had a separate audio process playing a saved speech mix. No GPU comparison.

Used the same video child counters and calculation as the earlier review.
Clicked Replay twice. Each observation is one interval with the raw
clock from `date -u +'%FT%T.%NZ'` and wchar from `cat /proc/<pid>/io`.

| PID | Start UTC on Dec 29 | End UTC | Initial wchar | Final wchar | Frames/s |
|---|---|---|---:|---:|---:|
| 143579 | 06:59:02.697089439 | 06:59:04.424610691 | 132775936 | 512475136 | 59.62 |
| 144750 | 06:59:09.361979941 | 06:59:11.077307453 | 118030336 | 497729536 | 60.05 |

Mean of the two elapsed times per emitted frame, using 3,686,400
bytes per frame, fell from 455.59 ms to 16.71 ms, about 96.3%.
The earlier intervals were PIDs 128689 and 128899. This measures
paced video pipe throughput. It cannot establish frame presentation,
input latency, every effect or performance on other hardware. Fitting
two halves of one shot can still slow motion. Procedural wipes use a
reduced mask for preview and the output raster for delivery.

## Audio

The upper-right tracker uses a local RNNoise estimate plus background,
low-frequency and high-frequency residuals. A buffered stereo mixer
applies selections after separation. The chart shows spectral centroids,
energy bands and dBFS, including traces excluded from playback.
Dotted sections indicate quiet audio. Speech combines voices. No
individual speaker recognition, re-identification or calibrated confidence
is implied. The chart is an editor audition of recorded material.

Observed solo, additive selection, Apply, retained selection and saved
gain regions in the native editor and its local revision store. The
initial speech-only region [100584,239201) on clip 1 had gains
[100,0,0,0]. It survived a save and reopen. The same project with
Picture Arrange exported H.264 1920 × 1080 and stereo AAC at 48000 Hz,
both 9.000 seconds according to ffprobe. The fixture has sparse
timing tones. It cannot qualify intelligibility, overlapping speakers,
click-to-audible delay, dropouts or device recovery. No physical
listening, Windows or macOS qualification was performed.

## Final native pass

Preview SHA-256 dcc6da67fddd53d8e77808d38c2b05221638f842bcee4a3b03eb0ce70d50c71b.
The same Linux review showed [Fade](fade.png), [Shape Wipe](shape-wipe.png)
and [Picture-in-Picture](inset.png) playing. Revisions 27–29 retained
the same [61488,207213) interval. A Smash Cut on the single shot displayed
the two-shot requirement. The [tracker](tracker.png) combined Speech
and Background. [Apply to track](applied.png) recorded [100,100,0,0]
for clip 1 across [0,432000) at revision 30. Undo restored the prior
regions at revision 33 and Redo reinstated the whole-track mix at 34.

Repeated the direct-input Picture Arrange observation with that mix,
same command, fixture, profile, cache policy and aggregation as above.
Clicked the card at (1405,251), then clicked again for replay. Collected
the same video process counters after a 0.72 s initial wait and a 1.6 s
sampling wait. Two intervals averaged 16.60 ms per emitted frame, about
96.4% less than the earlier 455.59 ms. Timing and scheduling jitter can
put individual short samples slightly above the 60 fps target.

| PID | Start UTC on Dec 29 | End UTC | Initial wchar | Final wchar | Frames/s |
|---|---|---|---:|---:|---:|
| 151016 | 07:04:55.025887857 | 07:04:56.737913728 | 73793536 | 453492736 | 60.16 |
| 152211 | 07:05:01.330813595 | 07:05:03.035991880 | 129548288 | 508788736 | 60.33 |

## CC-118 · Trade show tracker follow-up

This update supersedes the earlier pooled-only tracker description.
Open **Tracker** next to **Trade show**, or use **Clean up → Acoustic
source tracker**. Select an audio track and choose **Whole track** or
**Highlight**. Select a trace or its name to solo. Use Ctrl-click or
Command-click to combine estimates. **Levels** swaps the chart for the
gain controls in place. **Original** includes any existing source preset
and clip gain. **Apply** commits only the current track and time scope.

[Native panel showing the measured timing tones](trade-show-panel.png).
The white line follows playback and the aqua line marks analyzed audio.
The horizontal grid represents elapsed time from the displayed origin.
Frequency is a smoothed spectral centroid and shading spans the 10th
to 90th energy percentiles. Dots hold the last displayed frequency during
a pause. Crossing traces use the highlighted label choices.

**Track voices** enables local CPU inference on RNNoise speech using
[WeSpeaker ResNet34](../../../crates/creator-audio/assets/WeSpeaker-NOTICE.md).
It estimates the dominant voice in half-second blocks. Two matching
windows can assign an opening block before it enters the output queue.
Up to four temporary speaker profiles are retained across pauses.
Ambiguous speech remains unresolved. Cosine similarity is uncalibrated.
Replay of a completed analysis in the same scope and media revision can
reuse its in-memory turn map. Switching tracking off drops the cache.
Only ordinary gain intervals enter project history. If speech levels
differ, Apply finishes the remaining analysis before commit. This is
turn-based filtering. Concurrent voices can remain audible together.

### Linux native observations

Used the existing nine-second `docs/media/hd.mp4` project on an isolated
Linux x86-64 X11 display at 1500 × 960 with a separate local profile.
The first scratch profile on tmpfs could not initialize unnamed-project
version history. Repeating the workflow with a normal local profile
succeeded. The first two revisions used reduced motion. The next pass
used normal motion. The fixture contains timing tones and no dialogue.

- Revision 1 recorded speech and background at [87078,213966).
- Revision 2 recorded speech only on [0,432000). Saved and reopened.
- Revision 3 recorded [100,100,0,0] at [87078,213966) and preserved
  [100,0,0,0] on [0,87078) and [213966,432000). Read the regions from
  the local revision document and invoked Save. Preview SHA-256 for
  the panel image was
  `b8cc0fb58be53d59df05c952422c4ceb0a52cb58594325097fa8483fd732e75f`.

CC-49. The tracker expands to 133% of its initial width and height where
space permits. The unlabeled lower-left grip resized the chart, viewer
and timeline together in both directions. Reduced motion skips the
opening animation. The temporary grip size leaves the saved divider alone.

No comparative benchmark, physical listening or human UAT was performed.
Real speech, overlapping speakers, ID switches, audio device recovery,
dropouts, selection latency, frame rate, long-track throughput, native
Windows and Apple Silicon remain unqualified. The model runs through
the CPU thread budget. CUDA and MLX inference were not implemented here.

### Follow-up on resizing, selection and stereo isolation

CC-49. The December 29 correction supersedes the original resizing
behavior. Dragging the lower-left grip projects pointer motion onto
one diagonal, preserving the panel aspect ratio. The viewer narrows.
The timeline moves down at its existing height. The workspace scrolls
vertically while its header stays in place. Observed the
[enlarged panel](diagonal.png) and [same timeline after scrolling](scroll.png)
on preview SHA-256
`198f14197634cd511fec2f4d6fc9f9dd507dc58d442b55b31192c19ad52d376e`.

CC-50. [Open Recent](open-recent.png) shows one recent packet on a solid
#CCC background with a bold file name and lighter directory path. On
preview `ebcc21b33fc34040678ed4896f79d40bacc96835a361535485a20866b710d0d2`
the tracker also showed the two selected sources on replay and warned
before replacing several different saved mixes on the whole track.

CC-118 with CC-30 and CC-41. The latest worker shares inference for
highly correlated stereo and routes independent speech channels against
a shared pool of local identities. The threshold under **Levels** moves
weaker matches to **Unresolved** in queued audio and in Apply. Optional
`right_speech` preserves different channel levels. See the
[persistence register](../../../../docs/PROJECT_STATE_PERSISTENCE.md).
No voice vectors are written to the project. The callback fades between
routing gains. Saved intervals use their exact gain boundaries. This
does not establish sample equality during fades. Interaction checks with
the timing clip cannot verify channel attribution or speech quality.

CC-51. The user's revised requirement removes optional label expansion
from CC-51.03. Both tool rails use icons, tooltips and hidden scrollbars
for overflow. The original ticket text remains intact.

### Zoom and targeted signal removal

The chart accepts vertical wheel and trackpad deltas over the plot.
The pointer anchors both time and logarithmic frequency zoom. The maximum
is 8× or a quarter-second view, whichever gives less magnification, with a
1× minimum. **Fit** restores the full plot. The Linux wheel review at
[8×](zoom.png) showed two sources selected, as before zooming. Reversing
at each limit moved away from the bound. A physical touchpad was not
available for verification.

The [dots menu](signal-menu.png) offers Delete. The shared
[blurred confirmation](signal-confirmation.png) names the signal and clip.
Select a clip if more than one intersects the current selection. Confirm
to start a full-clip audition. Use **Before** to compare, the dots to
restore a removed component, or **Discard** to leave the listening copy.
An identified speaker uses the in-memory voice references from the
selection. A monitored clip is the retained span of one timeline
occurrence. A selection inside an occurrence expands to that entire
occurrence. Other occurrences and the source asset remain untouched.

On Linux preview SHA-256
`674ebe81d1a0e713dcfb94dd3b2256dd3a63d0e4e7e2a74f38027dc91c6444ad`,
selected **Background** from a shorter highlight in the timing fixture.
The [full clip preview](signal-preview.png) began playing. Reading
`settings.intent.acoustic_v1` from the local revision documents gave
the following observations.

| Action | Revision | Saved regions on clip 1, in 48 kHz source ticks |
| --- | ---: | --- |
| Confirm Delete | 3 | [0,87078) and [213966,432000) at [100,0,0,0], [87078,213966) at [100,100,0,0] |
| Add to timeline | 4 | [0,432000) at [100,0,0,0] |
| Toolbar Undo | 5 | Three regions identical to revision 3 |

Only the Background percentage changed. No signal energy, speech
intelligibility or overlap accuracy is inferred from a gain change.
The scrolled grip also followed a small down-left drag without the
previous reverse jump. Both icon rails rendered with no label toggle.
The test display and local profile were separate from the user's editor.

Verification commands run in `prod/` were `cargo check --locked --offline
-p creator-desktop`, `cargo build --locked --offline --profile preview
-p creator-desktop`, `target/preview/creator-desktop --self-check` and
`cargo run --locked -p creator-plan -- --write`. This was native UI
review of the existing timing fixture. No new tests were written.

### Current preview and remaining qualification

Final Linux preview SHA-256
`7a1181c72b1eec166b61af1e7ecabcb6af35c5e555b3eb4e113ca7ea32a77b45`.
The previous three gain intervals reopened at revision 5. Confirming
Background started [Full clip preview](full-clip.png). Restore on the
same row returned the removed count to zero, left the clip playing
and disabled Add to timeline. Discard returned to the main chart.
The revision stayed at 5. No installer or external publication was made.

| Work packages | Implemented in this upgrade | Unverified or outstanding |
| --- | --- | --- |
| NEA-01–02 | Existing timeline audio feeds a bounded, pre-mix device queue targeting 3.5 seconds. | Live microphone tracking, drift and long device runs |
| NEA-03–04 | Windowed forward FFT, centroid, 10th–90th energy bands and level measurements | General inverse STFT reconstruction and quality qualification |
| NEA-05–06 | Interactive chart, additive selection, threshold, direct labels, near-output mixing and gain ramps | Physical trackpad behavior, frame rate and click-to-audible latency |
| NEA-07–09 | RNNoise, stereo speech routing, per-session WeSpeaker embeddings, turn matching and replay cache | Overlap in a shared channel, real voice retention and false matches |
| NEA-10–12 | Local CPU budgeting, cancellation and stale-result rejection | Target-conditioned waveform extraction, accelerator comparison, deadline testing and device recovery |

### Implementation references

- [CC-118 tracker and editing commands](../../../apps/creator-desktop/src/main.rs#L3904), [chart](../../../apps/creator-desktop/src/ui/acoustic.rs) and [audio worker](../../../apps/creator-desktop/src/acoustic_monitor.rs)
- [CC-30 gain representation](../../../crates/creator-contracts/src/domain.rs#L346) and [validation](../../../crates/creator-core/src/cc_030.rs#L333)
- [CC-41 playback and export](../../../apps/creator-desktop/src/export.rs#L1510)
- [CC-49 workspace](../../../apps/creator-desktop/src/ui.rs#L5247), [CC-50 recent files](../../../apps/creator-desktop/src/ui.rs#L4841) and [CC-51 tool rail](../../../apps/creator-desktop/src/ui.rs#L655)

## CC-118 · Burst isolation and voice selection

The [detector](../../../apps/creator-desktop/src/acoustic_detection.rs)
measures peaks in half hops, positive spectral changes, flatness,
periodicity and local power changes. It groups short runs separately
from speaker turns. The [mixer](../../../apps/creator-desktop/src/acoustic_mask.rs)
uses complementary contributions across five speech bands and three
residual bands per channel. Whole-source removals have priority over
event routing. A speech estimate can still contain interference.

[Select an individual event](burst-preview.png) to hear a short cached
excerpt. The selection shows its position and duration. Delete event
and confirm to preview its removal. The whole-row menu covers all
occurrences of the selected class in the retained clip. Before restores
the previous sound temporarily. Add to timeline records the mix.

Observed the existing nine-second hd.mp4 timing clip in a separate
Linux profile on Xvfb. On preview
`6e9b19ceb61021ddc41529eec1e3b25618585279ab30bb92129e01cefb953a45`,
selected the orange burst at 0.490 s, played it, confirmed deletion,
then committed the preview. Revision 8 contained gain changes within
[23520,28800) source ticks. The previous three regions outside the
110 ms event were unchanged. The preceding run on
`9e7337316a78b018854d8ba3a887ef69cd737cf9865e947b5860c3ff9154e1f2`
recorded the edit at revision 6. Undo restored the prior three intervals
at revision 7. The screenshot predates the removed-trace correction.

The speaker path checks the fresh half of a matched window independently.
A local radial basis network uses WeSpeaker-labeled examples of spectral
shapes to weight competing bands. It needs clean examples of each voice.
It cannot guarantee separation when two voices share the same band.
No generic model download or third-party audio processing occurs at
runtime. The compute route remains local CPU with SIMD FFT and a bounded
Rayon pool. No accelerator has passed the CC-145-sub-2 equivalence and
speed gate. No physical listening, cross-platform device run, performance
comparison, identity accuracy measurement or human sign-off is implied.

### CC-118, CC-30 and CC-41 · Removal and export follow-up

The Linux preview with SHA-256
`e33c5d079fab0c96a64f528b6d3b05260888ec2dd499977c0416990bd5388d6f`
used the same isolated timing project, built with the preview command above.
[Only Speech kept](kept-speech.png) shows the removal preview before the
chart layout update. Revision 9 held 13 gain intervals spanning [0,432000).
The three residual gains and their explicit stereo bands were zero on
each interval. The native editor exported this project to isolated.mp4.
Removing Speech in the listening copy and committing created revision 10.
Exporting again to allremoved.mp4 produced silence. The staging directory
had to be on local storage because the project store rejects Linux tmpfs.

| File | Observation |
|---|---|
| isolated.mp4 | Nine seconds, H.264 and 48 kHz stereo AAC, mean −31.5 dB and maximum −10.6 dB via volumedetect |
| allremoved.mp4 | Both peak and RMS −inf dB across 432,128 decoded samples per channel including AAC padding |

```sh
ffprobe -v error -show_entries stream=codec_name,sample_rate,channels,duration -of compact isolated.mp4
ffmpeg -hide_banner -i isolated.mp4 -vn -af volumedetect -f null -
ffmpeg -hide_banner -i allremoved.mp4 -vn -af astats -f null -
```

These observations establish digital mute on this fixture. They say
nothing about a second speaker leaking into a retained speech estimate.

### CC-118 · Full-duration chart and isolation feedback

On December 29 the user confirmed successful isolation in their own
listening session. This is acceptance of that interaction only.
The entire CC-118 checklist and the subsequent chart changes have no
ticket-wide human sign-off.

The chart now assigns a separate row to each source. All rows share the
same clock. Within each row higher frequencies plot higher, with the
original frequency, band and level available on hover. The new layout
supersedes the shared frequency axis and two-axis zoom described above.
Wheel and touchpad zoom change the time span. **Fit** returns to the
whole scope. The current selection sets the axis from the start, while
the analysis marker advances independently of the white playhead.

The worker retains a bounded, time-binned overview. For long selections
each bin keeps a representative peak per source. Several events can
occupy a single pixel. A separate memory budget limits short event audio.
Use a narrower time highlight if the event is no longer cached. Short
previews cache separated samples behind the device queue. Longer
previews stream through another instance of the same local decoder on
demand, reusing the analysis map. The callback never waits on the chart.
None of this adds a new project field or changes original media.

In the isolated Linux native preview
`70781b3f903b971ba145f2ee003f4c2b3bb0628abd50f16e01012dc9f6193438`,
the [nine-second timing fixture](full-lanes.png) finished drawing before
playback started. Hover showed the component, Hz and dBFS. Wheel zoom
reached 2.94× and Fit restored the full interval. Playback reached
00:09.000. With a temporary copy of the existing aktiver.mp4 playback
fixture following the timing clip, [six independent rows](full-track.png)
reached 01:01.533 with the playhead at zero. The earlier portion stayed
visible through 00:37.866 of streamed playback. The isolated X11 server
stopped before the end of that run. These are functional observations,
not a latency comparison.

The final Linux preview
`05803ce62246c8ae29bfe9edc9d8d0ffdb6e2501fcfc2286ec1742b927b912fc`
reopened the same isolated project. With the playhead at zero the
[final panel](full-track-final.png) shows the full 01:01.533 interval,
six aligned lanes, individual menus and the zoom control at the default
panel size. The final tick includes milliseconds. The application
self-check exited successfully. No new test cases were added.

### CC-118 · Acoustic Signal Tracing

Clean up now opens one tool, **Acoustic Signal Tracing**. The audio
panel, timeline shortcut, chart and How-to Guide use the same name.
The former Trade show button, checkbox and edit command have been
removed. Existing project processing is retained for playback and
export. Earlier screenshots predate this rename. Visual acceptance of
the renamed controls is pending.

### CC-118 · Recurring voice profiles in Acoustic Signal Tracing

Track voices scans the selected track or highlight on the analysis worker
before the first audition. Each 250 ms interval uses a centered 500 ms
WeSpeaker window. Up to 48 candidates compete for four speaker lanes.
A short fingerprint can qualify by recurring after a gap. A continuous
match can qualify after four intervals. The final pass compares earlier
and later matches with the same profiles. A cosine below 0.45 or a lead
under 0.075 over the next candidate leaves that interval unresolved.

One continuous match counts once, including when both channels match.
The greatest cumulative matched duration determines the dominant profile.
Levels shows the cosine between each profile and the dominant profile.
The counts precede user filtering. Similarity is not a probability.
Replay can reuse the in-memory turn map. The initial pass adds work
before listening. The fingerprint budget is capped at the lesser of
128 MiB and one eighth of the memory budget. An over-budget selection
prompts the user to highlight a shorter range.

Linux CPU preview built with
`cargo build --locked --offline --profile preview -p creator-desktop`.
The observed binary had SHA-256
`e527ecc7ce385748a55d57803f4fb56f2438b37b1cf972124ee0e40d0df6070d`.
An isolated Xvfb session ran the preview with
`--reduced-motion --open "$HOME/scope.ccpro"` on a private copy of
testbed_vids. Whole track → DELIVERT → Track voices → Levels showed
the following estimates for clip 7 over 22.575 seconds.

| Profile | Appearances | Matched seconds | Similarity to A |
| --- | ---: | ---: | ---: |
| A | 11 | 8.50 | Dominant |
| B | 1 | 1.25 | 0.37 |
| C | 1 | 1.00 | 0.13 |
| D | 2 | 0.75 | 0.28 |

The profile count does not establish how many people spoke. Unresolved
audio remained. Listening for the reported background voice, overlap
accuracy, applied mix and export with these profiles, Windows and macOS
remain unverified. No new tests or latency benchmarks were run.

A display-only follow-up replaced the missing star glyph with a drawn
circle. The rebuilt Linux preview
`08556627b0652e918cd7afcb12ce5b04165eea3edfea7e98b8f36125421df104`
passed `target/preview/creator-desktop --self-check`. The marker itself
awaits visual verification.

### CC-118 · Adaptive spectral masking

Choose **Track voices** for the track or highlight. Once a dominant
match is available, the worker compares the incoming speech spectrum
against a weighted 64-cell envelope of that voice. It reuses voiced
10 ms feature windows from the 16 kHz embedding pass. An overlapping
FFT at the output sample rate then estimates local excess every 10 ms.
The estimate discounts likely harmonics and unvoiced consonants. Separate
named secondary turns, competing speaker bands and active bursts retain
their existing routing. Unresolved speech can still be affected.

The mixer assigns a smoothed share of each of five stereo speech bands to
**Residual noise**. The lane shows the estimate at full strength before
mixing. It can include wanted speech. The faint energy bars on the
original speech trace remain a display of frequency spread. They are
not a noise mask. This is band attenuation, with limited separation when
two speakers occupy the same band.

- Click **Residual noise** to hear the estimated interference alone.
- **All** resets the mix to the original. To keep the saved mix, use
  **Levels** and mute Residual noise directly before soloing anything.
- Move **Voice isolation** to adjust the split. At 0% none moves to
  Residual noise. At 25%, 50%, 75% and 100% it uses the gentle, balanced,
  aggressive and maximum portions of the estimate. These are control
  positions, not measured percentages of unwanted audio removed.
- With all lanes at unity the contributions recombine. **Apply to range**
  or **Apply to track** commits the mix. **… → Delete** previews removal
  over the retained clip, including outside a highlight. Confirm with
  **Add to timeline**. The original asset is unchanged.

The decoder, FFT plan, thread budget, cancellation and bounded memory
limits stay on the existing analysis path. The final preview caches the
bin map and avoids a duplicate transform for identical stereo windows
with equal match scores. The audio callback uses the gain projection only.
CPU FFT dispatch uses the existing RustFFT AVX, SSE and NEON features.
The CC-145-sub-2 audio equivalence and performance gate is open. This
mask has no qualified CUDA or MLX implementation. The first buffer now
subtracts the low-pass taps from highest to lowest, as in streamed replay
and the export graph.

**Linux observation** using the existing native DELIVERT exercise with
Xvfb, isolated settings, ALSA null output and a private copy of the
project. Built with
`cargo build --locked --offline --profile preview -p creator-desktop`.
Preview SHA-256
`ea0f57bfc531f96a9c894a5065aef0f0d1d4b25cccacdf168072c851bd933a9e`
showed the Residual noise lane, solo playback with the other lanes muted,
the confirmation dialog and a removed lane with no plotted signal.
At 75% isolation, Add to timeline and manual Save produced revision 156.
Reading the saved `settings.intent.acoustic_v1` showed 1,786 intervals
on clip 7, all with retirement bit 4. Both channel gains for background,
rumble and hiss stayed at 100 throughout. This verifies targeting of the
stored bands. No physical listening, separation accuracy, device latency,
Windows or Apple Silicon qualification is implied. No new tests were added.

The optimized Linux preview
`8d49f616df7a1a9321fa2785d52f2e5e6b447c89ecb610c79a1e8a3676f19771`
passed `target/preview/creator-desktop --self-check`. That general
check reports speech unavailable in creator-analysis. The desktop
WeSpeaker path ran separately in the native UI. On the same DELIVERT
selection, Levels showed Balanced at 50%. Reset returned to 75%.
The same deletion and Save produced an identical `acoustic_v1` array
to the first run, including all 1,786 intervals. Undo and Save at
revision 157 restored the original empty array. The unpaced virtual
output reported a low buffer during playback. Physical dropout and
speech quality checks remain open.

The first export lost its isolated X display during encoding. On the
optimized preview, reopening revision 156 and choosing Small File Size
completed a 1280 × 720 H.264 export. The existing ffprobe and FFmpeg
volumedetect checks above on residual720.mp4 reported 78.333333 s video,
78.330354 s stereo AAC at 48 kHz, 7,520,256 decoded channel samples,
mean −9.8 dB and maximum 0.0 dB. Peak level is for the whole project.
These checks establish decodable output, without isolating the change in
voice quality. Output SHA-256
`bab64fcd2b9fef2eac5f197280c9b21e782a78c9a47520626e1ec3be70bf2dce`.
No timing comparison was run.
