<img src="assets/Nexyra_Content_Creator_Pro_Feature_Banner.svg" width="100%" alt="Nexyra Content Creator Pro">

<p align="center">
  <img src="prod/assets/brand/cc-pro-v7.png" width="96" alt="Content Creator Pro icon">
</p>

<h1 align="center">Content Creator Pro</h1>

<p align="center">
  <a href="#walkthrough">See the editor</a> ·
  <a href="https://github.com/nexyra-builds/content-creator-pro/releases">All releases</a> ·
  <a href="DEVELOPER.md">Build from source</a>
</p>

# Best Video Editing Software System - open source

Create professional product and service videos with one-click timeline editing. Content Creator Pro automates video, image, audio, animation, and transition workflows traditionally found in Apple Final Cut Pro and Adobe Premiere Pro. Its integrated <strong>ChatGPT</strong> and ManimGL tools let you turn simple prompts into stunning marketing, product, and service animations, inspired by 3Blue1Brown.

Content Creator Pro brings screen recording, multitrack editing, and animation into one open source desktop app. Record a walkthrough with your camera in the corner, clean up the narration, and add an animated explanation to the timeline. You can edit and export locally without a subscription or a publisher watermark.

## Download the best open source video editing software, Ignite your passion for photography and master the techniques to become a professional.

<!-- installer-downloads:start -->
### Download Content Creator Pro v0.0.7 installer for your computer

- [**Windows 10 or 11, 64-bit (.exe)**][windows-exe] — use the EXE for standard setup or the [**MSI for managed installation (.msi)**][windows-msi]. Compatible NVIDIA GPUs support CUDA processing and NVENC video encoding.
- [**Ubuntu 22.04 or newer, 64-bit (.deb)**][ubuntu-deb] — the DEB selects the runtime automatically, including on Ubuntu 26.04. Compatible NVIDIA GPUs support CUDA and NVENC. The alternative Snap on the releases page is a local build without a Snap Store assertion.
- [**Mac with Apple silicon (M1 or later), macOS 14 or newer (.dmg)**][mac-dmg] — open the DMG and drag Content Creator Pro into Applications. Supported tasks can use Apple MLX and VideoToolbox.

[windows-exe]: https://github.com/nexyra-builds/content-creator-pro/releases/download/v0.0.7/Windows-10-and-11_64-bit-x64_Standard-Setup_Nexyra-0.0.7.exe
[windows-msi]: https://github.com/nexyra-builds/content-creator-pro/releases/download/v0.0.7/Windows-10-and-11_64-bit-x64_Managed-Setup_Nexyra-0.0.7.msi
[ubuntu-deb]: https://github.com/nexyra-builds/content-creator-pro/releases/download/v0.0.7/Ubuntu-22.04-and-newer-including-26.04_64-bit-amd64_Nexyra-0.0.7.deb
[mac-dmg]: https://github.com/nexyra-builds/content-creator-pro/releases/download/v0.0.7/macOS-14-and-newer_Apple-Silicon-M1-and-newer_Nexyra-0.0.7.dmg
<!-- installer-downloads:end -->

**No dedicated GPU required.** CPU processing is available on all three platforms. Open **Settings → Performance** to review your hardware and adjust resource limits. For preview status, signing details, and checksums, see [GitHub Releases](https://github.com/nexyra-builds/content-creator-pro/releases).

## Walkthrough

### 1. Record a picture-in-picture tutorial

Open **Settings → Devices** to preview your camera and choose a background. Select **Record** to capture your screen, then play the recording back to check that the camera inset leaves the important parts of your demo visible.

![Content Creator Pro playing a screen recording with a camera inset in the lower right and its audio waveform below](prod/docs/measurements/recording-2026-12-27/scene-replay.png)

### 2. Cut your footage on a multitrack timeline

Choose **+ Track** to add a layer. Keep the main recording on one video track and place a close-up above it. Line up the cut with the narration waveform so the detail appears just as you mention it.

![The timeline with stacked video clips, audio waveforms, and the track menu open](prod/docs/measurements/recording-2026-12-27/unified-tracks.png)

<table>
<tr>
<td width="60%" valign="top">

### 3. Find unwanted sounds

Select an audio track and open **Tracker**. Click a spike to hear it, compare the result with **Original**, then apply the change to a highlighted range or the whole track.

<img src="prod/docs/measurements/acoustic-2026-12-29/full-track-final.png" alt="Acoustic source tracker showing speech, hiss, rumble, and sharp transients" width="100%">

</td>
<td width="40%" valign="top">

### 4. Follow your export

Choose **Export** to render the timeline. Watch the frame count, estimated time remaining, and resource usage as the video renders.

<img src="prod/docs/measurements/recording-2026-12-27/export-readings.png" alt="Export panel showing frame progress, CPU, RAM, GPU usage, and time remaining" width="278">

</td>
</tr>
</table>

For keyboard shortcuts and editing tips, open **Settings → How-to Guide**.

Click the arrow beside **Export video** to spotlight the **Export** button in the editor. The spotlight shows your shortcut without starting an export.

<table>
  <tr>
    <th width="60%">Find the shortcut for your computer</th>
    <th width="40%">See the control in the editor</th>
  </tr>
  <tr>
    <td><a href="docs/screenshots/shortcut-list.png"><img src="docs/screenshots/shortcut-list.png" width="100%" alt="Six How-to Guide rows with arrows and keyboard shortcuts for macOS, Windows, and Linux. Export video is the last row."></a></td>
    <td><a href="docs/screenshots/export-spotlight.png"><img src="docs/screenshots/export-spotlight.png" width="100%" alt="A blue and cyan spotlight outlines the Export button beside a card showing Ctrl + E on Linux."></a></td>
  </tr>
</table>

### 5. Choose what the app can record

Open **Settings → Security → Recording access**. For a voiceover, allow the microphone and leave screen recording, webcam and computer audio blocked. Choose **Apply access rights** and confirm with the displayed PIN. Your choices last only for this app session. Your operating system may also ask for permission.

You can block an input at any time. If it’s in use, the app ends the preview or stops and saves the recording.

[![Recording access with a pending microphone change and all other inputs blocked.](docs/screenshots/recording-access.png)](docs/screenshots/recording-access.png)

### 6. Preview a transition before applying it

Select a video clip and open **Tools → Transitions**. Click **Dissolve** to see the scenes blend, then try **Wipe** to compare the same cut. Choose **Apply to timeline** to keep the one you like.

[![Scene transitions beside the video preview, with Dissolve, Wipe and other choices.](docs/screenshots/transitions.png)](docs/screenshots/transitions.png)

### 7. Create depth with parallax

Choose **+ Track → Parallax**. Right-click a layer to add media. Place nearby objects on **Layer 1** and use the **+** beside **Parallax** to add more distant layers. For a seascape, move the foreground waves faster than the horizon.

Select a layer or highlight a section, then open **Focus here → Parallax**. Choose **Spline** and click at least three points in the viewer to draw a curve. Drag a point to adjust it, press **Delete** to undo the last point or **Esc** to finish drawing. Set **Pan speed** and choose **Apply parallax**.

[![Four numbered anchors trace a curved camera path over waves with Spline selected.](docs/screenshots/parallax.png)](docs/screenshots/parallax.png)

### 8. Record narration at the playhead

Move the playhead to the first frame that needs a voiceover. Open **Tools → Record narration** and choose **Allow microphone** if prompted. Check the start time, choose **Start narration**, then **Stop and add** to place your take on the timeline. Choose **Discard** to try again.

[![Record narration showing the start time and the Allow microphone button.](docs/screenshots/narration.png)](docs/screenshots/narration.png)

### 9. Report a bug or request a feature

Content Creator Pro has no in-app usage analytics. You decide what to share. Open **Help → Report a bug or request a feature…** in the top-left menu. Choose **Report a Bug** or **Feature Request** and describe what happened or what you’d like to do.

Review your report and remove any private information before choosing **Submit to GitHub**. Your report goes directly to our [public GitHub issue tracker](https://github.com/nexyra-builds/content-creator-pro/issues).

[![The Help menu with Report a bug or request a feature below Documentation.](docs/screenshots/help-feedback.png)](docs/screenshots/help-feedback.png)

---

### Citations

 The Manim Community Developers. (2026). Manim – Mathematical Animation Framework (Version v0.22.1) [Computer software]. https://www.manim.community/
