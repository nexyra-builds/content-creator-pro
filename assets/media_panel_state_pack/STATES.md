# Media panel — 78 rendered state views

This catalog documents the supported visual state classes of the supplied media-panel prototype. It covers the default layout, grouping, Project/Library scopes, menus, search, all six assets, local usage indicators, preview backgrounds, keyboard focus, local import results, and narrow layouts.

**These are rendered state views. They are not captured screenshots, browser-validation evidence, or proof of implemented native Rust application behavior.** Static HTML/CSS rendering may be used to present the configurations. Interaction labels describe the actions represented by each view.

The catalog is finite. It does not enumerate every combination of arbitrary filenames, search strings, imported content, themes, focus targets, and action sequences.

## Reading the catalog

- IDs and filenames are unique and ordered from 001 through 078.
- The standard panel width is 440 CSS pixels. Views 071–078 use 320 CSS pixels.
- Views 002 and 072 use the light product theme. All other views use the dark product theme.
- A light or dark *preview background* changes only the surface behind the preview image; it does not change the product theme.
- The video group contains one static animation poster. The six supplied image layers are the boat, background waves, foreground waves, and fog at 20%, 40%, and 60%.
- Boat and background waves start with a Used badge. Usage-toggle views invert one asset’s local example status.
- Imports represent the local result states for a transparent combined scene and an example named copy of the isolated boat. Native file-picker UI is outside this catalog.

## State table

| ID | Filename | State represented | Category | Theme | Width (CSS px) |
| --- | --- | --- | --- | --- | ---: |
| 001 | 001_project-default-dark.png | Project — default, dark | panel | dark | 440 |
| 002 | 002_project-default-light.png | Project — default, light | panel | light | 440 |
| 003 | 003_project-all-groups-expanded.png | Project — both groups expanded | grouping | dark | 440 |
| 004 | 004_project-video-expanded-images-collapsed.png | Project — Videos expanded, Images collapsed | grouping | dark | 440 |
| 005 | 005_project-all-groups-collapsed.png | Project — both groups collapsed | grouping | dark | 440 |
| 006 | 006_library-images-expanded.png | Library — Images expanded | scope | dark | 440 |
| 007 | 007_library-images-collapsed.png | Library — Images collapsed | scope | dark | 440 |
| 008 | 008_project-add-menu.png | Project — Add menu | global-menu | dark | 440 |
| 009 | 009_project-panel-menu.png | Project — panel menu | global-menu | dark | 440 |
| 010 | 010_library-add-menu.png | Library — Add menu | global-menu | dark | 440 |
| 011 | 011_library-panel-menu.png | Library — panel menu | global-menu | dark | 440 |
| 012 | 012_search-boat.png | Search — Boat | search | dark | 440 |
| 013 | 013_search-waves.png | Search — Waves | search | dark | 440 |
| 014 | 014_search-fog.png | Search — Fog | search | dark | 440 |
| 015 | 015_search-fog-40.png | Search — Fog 40% | search | dark | 440 |
| 016 | 016_search-animation-video-expanded.png | Search — Animation | search | dark | 440 |
| 017 | 017_project-search-no-results.png | Project — no search results | search | dark | 440 |
| 018 | 018_library-search-no-results.png | Library — no search results | search | dark | 440 |
| 019 | 019_boat-hover.png | Boat — hover | asset-hover | dark | 440 |
| 020 | 020_boat-selected.png | Boat — selected | asset-selection | dark | 440 |
| 021 | 021_boat-menu.png | Boat — item menu | asset-menu | dark | 440 |
| 022 | 022_waves-background-hover.png | Background waves — hover | asset-hover | dark | 440 |
| 023 | 023_waves-background-selected.png | Background waves — selected | asset-selection | dark | 440 |
| 024 | 024_waves-background-menu.png | Background waves — item menu | asset-menu | dark | 440 |
| 025 | 025_waves-foreground-hover.png | Foreground waves — hover | asset-hover | dark | 440 |
| 026 | 026_waves-foreground-selected.png | Foreground waves — selected | asset-selection | dark | 440 |
| 027 | 027_waves-foreground-menu.png | Foreground waves — item menu | asset-menu | dark | 440 |
| 028 | 028_fog-20-hover.png | Fog 20% — hover | asset-hover | dark | 440 |
| 029 | 029_fog-20-selected.png | Fog 20% — selected | asset-selection | dark | 440 |
| 030 | 030_fog-20-menu.png | Fog 20% — item menu | asset-menu | dark | 440 |
| 031 | 031_fog-40-hover.png | Fog 40% — hover | asset-hover | dark | 440 |
| 032 | 032_fog-40-selected.png | Fog 40% — selected | asset-selection | dark | 440 |
| 033 | 033_fog-40-menu.png | Fog 40% — item menu | asset-menu | dark | 440 |
| 034 | 034_fog-60-hover.png | Fog 60% — hover | asset-hover | dark | 440 |
| 035 | 035_fog-60-selected.png | Fog 60% — selected | asset-selection | dark | 440 |
| 036 | 036_fog-60-menu.png | Fog 60% — item menu | asset-menu | dark | 440 |
| 037 | 037_boat-marked-unused-menu.png | Boat — marked unused | usage | dark | 440 |
| 038 | 038_waves-background-marked-unused-menu.png | Background waves — marked unused | usage | dark | 440 |
| 039 | 039_waves-foreground-marked-used-menu.png | Foreground waves — marked used | usage | dark | 440 |
| 040 | 040_fog-20-marked-used-menu.png | Fog 20% — marked used | usage | dark | 440 |
| 041 | 041_fog-40-marked-used-menu.png | Fog 40% — marked used | usage | dark | 440 |
| 042 | 042_fog-60-marked-used-menu.png | Fog 60% — marked used | usage | dark | 440 |
| 043 | 043_boat-preview-checkerboard.png | Boat — preview on checkerboard | preview | dark | 440 |
| 044 | 044_boat-preview-light.png | Boat — preview on light | preview | dark | 440 |
| 045 | 045_boat-preview-dark.png | Boat — preview on dark | preview | dark | 440 |
| 046 | 046_waves-background-preview-checkerboard.png | Background waves — preview on checkerboard | preview | dark | 440 |
| 047 | 047_waves-background-preview-light.png | Background waves — preview on light | preview | dark | 440 |
| 048 | 048_waves-background-preview-dark.png | Background waves — preview on dark | preview | dark | 440 |
| 049 | 049_waves-foreground-preview-checkerboard.png | Foreground waves — preview on checkerboard | preview | dark | 440 |
| 050 | 050_waves-foreground-preview-light.png | Foreground waves — preview on light | preview | dark | 440 |
| 051 | 051_waves-foreground-preview-dark.png | Foreground waves — preview on dark | preview | dark | 440 |
| 052 | 052_fog-20-preview-checkerboard.png | Fog 20% — preview on checkerboard | preview | dark | 440 |
| 053 | 053_fog-20-preview-light.png | Fog 20% — preview on light | preview | dark | 440 |
| 054 | 054_fog-20-preview-dark.png | Fog 20% — preview on dark | preview | dark | 440 |
| 055 | 055_fog-40-preview-checkerboard.png | Fog 40% — preview on checkerboard | preview | dark | 440 |
| 056 | 056_fog-40-preview-light.png | Fog 40% — preview on light | preview | dark | 440 |
| 057 | 057_fog-40-preview-dark.png | Fog 40% — preview on dark | preview | dark | 440 |
| 058 | 058_fog-60-preview-checkerboard.png | Fog 60% — preview on checkerboard | preview | dark | 440 |
| 059 | 059_fog-60-preview-light.png | Fog 60% — preview on light | preview | dark | 440 |
| 060 | 060_fog-60-preview-dark.png | Fog 60% — preview on dark | preview | dark | 440 |
| 061 | 061_keyboard-focus-add.png | Keyboard focus — Add | keyboard | dark | 440 |
| 062 | 062_keyboard-focus-library-tab.png | Keyboard focus — Library tab | keyboard | dark | 440 |
| 063 | 063_keyboard-focus-search.png | Keyboard focus — Search | keyboard | dark | 440 |
| 064 | 064_keyboard-focus-images-heading.png | Keyboard focus — Images heading | keyboard | dark | 440 |
| 065 | 065_keyboard-focus-boat.png | Keyboard focus — Boat | keyboard | dark | 440 |
| 066 | 066_keyboard-focus-asset-preview-action.png | Keyboard focus — Preview action | keyboard | dark | 440 |
| 067 | 067_keyboard-focus-preview-background.png | Keyboard focus — preview background | keyboard | dark | 440 |
| 068 | 068_import-one-image-result.png | Local import — one image added | import | dark | 440 |
| 069 | 069_import-two-images-result.png | Local import — two images added | import | dark | 440 |
| 070 | 070_imported-scene-preview.png | Local import — imported image preview | import | dark | 440 |
| 071 | 071_narrow-project-default-dark.png | Narrow — default, dark | responsive | dark | 320 |
| 072 | 072_narrow-project-default-light.png | Narrow — default, light | responsive | light | 320 |
| 073 | 073_narrow-touch-default.png | Narrow touch — default | responsive | dark | 320 |
| 074 | 074_narrow-touch-add-menu.png | Narrow touch — Add menu | responsive | dark | 320 |
| 075 | 075_narrow-left-column-item-menu.png | Narrow — left-column item menu | responsive | dark | 320 |
| 076 | 076_narrow-right-column-item-menu.png | Narrow — right-column item menu | responsive | dark | 320 |
| 077 | 077_narrow-fog-60-preview-dark.png | Narrow — Fog 60% preview | responsive | dark | 320 |
| 078 | 078_narrow-search-no-results.png | Narrow — no search results | responsive | dark | 320 |

## Actions represented

- **001 — Project — default, dark:** Resting state: Videos collapsed, Images expanded, and no asset selected.
- **002 — Project — default, light:** The same resting state with the light product appearance.
- **003 — Project — both groups expanded:** Open Videos while Images remains expanded.
- **004 — Project — Videos expanded, Images collapsed:** Open Videos and collapse Images.
- **005 — Project — both groups collapsed:** Collapse both available groups.
- **006 — Library — Images expanded:** Switch to Library; the example video is hidden and the six shared images remain.
- **007 — Library — Images collapsed:** Switch to Library, then collapse Images.
- **008 — Project — Add menu:** Open Add to expose Import files and the disabled Record entry.
- **009 — Project — panel menu:** Open Media options to expose Collapse groups and Expand groups.
- **010 — Library — Add menu:** Open Add in Library scope.
- **011 — Library — panel menu:** Open Media options in Library scope.
- **012 — Search — Boat:** Search boat; one image matches and the video group is hidden.
- **013 — Search — Waves:** Search waves; two images match.
- **014 — Search — Fog:** Search fog; three images match.
- **015 — Search — Fog 40%:** Search 40%; one image matches.
- **016 — Search — Animation:** Search animation and expand Videos; the poster appears and Images shows zero matches.
- **017 — Project — no search results:** Search for a term that matches no example asset.
- **018 — Library — no search results:** Show the zero-result state in Library scope.
- **019 — Boat — hover:** Represent pointer hover over the thumbnail without selection; its menu trigger is revealed.
- **020 — Boat — selected:** Select the asset, then move the pointer away; selection and the available menu trigger remain.
- **021 — Boat — item menu:** Open the asset menu, showing Preview and the action matching its initial Used status.
- **022 — Background waves — hover:** Represent pointer hover over the thumbnail without selection; its menu trigger is revealed.
- **023 — Background waves — selected:** Select the asset, then move the pointer away; selection and the available menu trigger remain.
- **024 — Background waves — item menu:** Open the asset menu, showing Preview and the action matching its initial Used status.
- **025 — Foreground waves — hover:** Represent pointer hover over the thumbnail without selection; its menu trigger is revealed.
- **026 — Foreground waves — selected:** Select the asset, then move the pointer away; selection and the available menu trigger remain.
- **027 — Foreground waves — item menu:** Open the asset menu, showing Preview and the action matching its initial Used status.
- **028 — Fog 20% — hover:** Represent pointer hover over the thumbnail without selection; its menu trigger is revealed.
- **029 — Fog 20% — selected:** Select the asset, then move the pointer away; selection and the available menu trigger remain.
- **030 — Fog 20% — item menu:** Open the asset menu, showing Preview and the action matching its initial Used status.
- **031 — Fog 40% — hover:** Represent pointer hover over the thumbnail without selection; its menu trigger is revealed.
- **032 — Fog 40% — selected:** Select the asset, then move the pointer away; selection and the available menu trigger remain.
- **033 — Fog 40% — item menu:** Open the asset menu, showing Preview and the action matching its initial Used status.
- **034 — Fog 60% — hover:** Represent pointer hover over the thumbnail without selection; its menu trigger is revealed.
- **035 — Fog 60% — selected:** Select the asset, then move the pointer away; selection and the available menu trigger remain.
- **036 — Fog 60% — item menu:** Open the asset menu, showing Preview and the action matching its initial Used status.
- **037 — Boat — marked unused:** Toggle the local example usage state to unused, then reopen the item menu to show the changed command. No real timeline is changed.
- **038 — Background waves — marked unused:** Toggle the local example usage state to unused, then reopen the item menu to show the changed command. No real timeline is changed.
- **039 — Foreground waves — marked used:** Toggle the local example usage state to used, then reopen the item menu to show the changed command. No real timeline is changed.
- **040 — Fog 20% — marked used:** Toggle the local example usage state to used, then reopen the item menu to show the changed command. No real timeline is changed.
- **041 — Fog 40% — marked used:** Toggle the local example usage state to used, then reopen the item menu to show the changed command. No real timeline is changed.
- **042 — Fog 60% — marked used:** Toggle the local example usage state to used, then reopen the item menu to show the changed command. No real timeline is changed.
- **043 — Boat — preview on checkerboard:** Open the image preview and select the checkerboard preview background while retaining the image alpha.
- **044 — Boat — preview on light:** Open the image preview and select the light preview background while retaining the image alpha.
- **045 — Boat — preview on dark:** Open the image preview and select the dark preview background while retaining the image alpha.
- **046 — Background waves — preview on checkerboard:** Open the image preview and select the checkerboard preview background while retaining the image alpha.
- **047 — Background waves — preview on light:** Open the image preview and select the light preview background while retaining the image alpha.
- **048 — Background waves — preview on dark:** Open the image preview and select the dark preview background while retaining the image alpha.
- **049 — Foreground waves — preview on checkerboard:** Open the image preview and select the checkerboard preview background while retaining the image alpha.
- **050 — Foreground waves — preview on light:** Open the image preview and select the light preview background while retaining the image alpha.
- **051 — Foreground waves — preview on dark:** Open the image preview and select the dark preview background while retaining the image alpha.
- **052 — Fog 20% — preview on checkerboard:** Open the image preview and select the checkerboard preview background while retaining the image alpha.
- **053 — Fog 20% — preview on light:** Open the image preview and select the light preview background while retaining the image alpha.
- **054 — Fog 20% — preview on dark:** Open the image preview and select the dark preview background while retaining the image alpha.
- **055 — Fog 40% — preview on checkerboard:** Open the image preview and select the checkerboard preview background while retaining the image alpha.
- **056 — Fog 40% — preview on light:** Open the image preview and select the light preview background while retaining the image alpha.
- **057 — Fog 40% — preview on dark:** Open the image preview and select the dark preview background while retaining the image alpha.
- **058 — Fog 60% — preview on checkerboard:** Open the image preview and select the checkerboard preview background while retaining the image alpha.
- **059 — Fog 60% — preview on light:** Open the image preview and select the light preview background while retaining the image alpha.
- **060 — Fog 60% — preview on dark:** Open the image preview and select the dark preview background while retaining the image alpha.
- **061 — Keyboard focus — Add:** Represent keyboard focus on the closed Add summary.
- **062 — Keyboard focus — Library tab:** Focus the Library tab without activating it; Project remains the selected scope.
- **063 — Keyboard focus — Search:** Focus the empty search field.
- **064 — Keyboard focus — Images heading:** Focus the Images group summary without toggling it.
- **065 — Keyboard focus — Boat:** Focus the Boat thumbnail without selecting it; its contextual menu trigger becomes available.
- **066 — Keyboard focus — Preview action:** Open the Boat item menu and focus its Preview command.
- **067 — Keyboard focus — preview background:** Open the Boat preview and focus the background selector.
- **068 — Local import — one image added:** Represent successful local import of the transparent combined scene: seven images and eight total Project assets.
- **069 — Local import — two images added:** Represent successful local import of two example images: eight images and nine total Project assets. This is an in-panel result, not a native file-picker view.
- **070 — Local import — imported image preview:** Open the imported transparent combined scene in the prototype preview; the prototype uses generic imported-image metadata.
- **071 — Narrow — default, dark:** Represent the default panel at 320 CSS pixels with a fine pointer.
- **072 — Narrow — default, light:** Represent the default narrow panel in light appearance.
- **073 — Narrow touch — default:** Represent the hover:none style: persistent item-menu triggers and larger touch targets.
- **074 — Narrow touch — Add menu:** Open the Add menu under the narrow touch layout.
- **075 — Narrow — left-column item menu:** Show the Boat menu opening toward the panel interior from the left column.
- **076 — Narrow — right-column item menu:** Show the background-wave menu opening toward the panel interior from the right column.
- **077 — Narrow — Fog 60% preview:** Open the Fog 60% preview on a dark background at narrow width.
- **078 — Narrow — no search results:** Represent the narrow zero-result search state.

## Explicit prototype limitations

### Scope and persistence

Project and Library are visual scopes over the same example image objects. Library hides the video group; it is not an independently persisted asset library. Imports and Used status changes are shared by those scopes in the running prototype, and page reload resets the example state.

The Add menu contains a working local image-input trigger and a disabled Record entry. The Record label indicates that recording belongs to the actual editor; no recording flow is implemented in this prototype.

### Timeline and video

Add to timeline and Remove from timeline change only a local Used badge and action label. They do not connect to an editor, create or remove real timeline occurrences, seek, or play media. The supplied video is a poster cropped from the user-provided screenshot; no playable video source is available.

### Preview behavior

The six original image previews use embedded thumbnail data while displaying source-dimension metadata. They are not independently loaded original-resolution inspectors. The image alpha is preserved; the light/dark/checkerboard setting changes the background behind it.

Preview background choice is retained between preview openings within one running prototype session. The state catalog explicitly supplies a preview background for every view, so a renderer should not rely on a previous view’s state.

The prototype uses generic imported-image metadata reading Image · Transparent preview even for imported opaque images. The selected scene fixture is transparent. This wording should not be treated as automatic alpha detection.

The absolutely positioned preview can extend beyond the panel when the underlying search result is very short. The 18-image preview matrix uses the full collection. Rendering should include the complete preview surface rather than clipping it to an undersized parent.

### Menus, search, and keyboard

Menus close when their summary is toggled, another menu opens, an action is chosen, or Escape is pressed. The prototype does not implement outside-click dismissal. Escape closes menus without explicitly restoring focus to the corresponding trigger.

Images search their filename and display name. Video search checks the fixed tokens animation, mov, and video rather than the complete displayed video filename.

Keyboard-focus views illustrate the intended focused target. Static rendering does not prove browser focus-visible behavior, tab order, accessibility-tree output, focus restoration, or assistive-technology interoperability.

### Scrolling and responsive behavior

The fragment grows with its contents and has no native Rust media scroller or collection virtualization. These views do not demonstrate a scrolling performance fix. The narrow touch states represent the hover:none stylesheet branch; width alone does not establish a touch device in a browser.

### States intentionally excluded

- Native operating-system file-picker dialogs.
- Recording setup, camera/microphone permission, recording progress, and recording errors.
- Video playback and audio playback or audio-asset controls.
- Missing-media detection, relinking, thumbnail loading, generation progress, and error recovery.
- Multiple selection, bulk operations, drag-and-drop import, and timeline placement.
- Real timeline occurrences, playback, removal, or undo.
- Persistent folders, sorting controls, and saved application state.

Those flows may be designed separately, but they are not supported states of the current prototype and must not be presented as existing application behavior.

## Machine-readable configuration

state_catalog.json contains the same 78 IDs, unique output filenames, titles, categories, themes, widths, and explicit state configurations. Missing media or unsupported flows should not be synthesized from that file.

The state fields are scope, videos_open, images_open, search, selected_asset, hovered_asset, menu, menu_asset, toggle_used_asset, preview_asset, preview_background, focus_target, import_count, and touch. Null means that the relevant interaction is inactive. Asset references use basenames. The import fixtures are declared once in the catalog.
