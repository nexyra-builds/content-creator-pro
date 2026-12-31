//! CC-48 / CC-51 / CC-55. Local line artwork for the compact native tool rail.
use iced::widget::svg;
use creator_contracts::domain::TransitionStyle;
// CC-89. Keep labels and vector artwork with the same typed choices as the renderer.
pub static TRANSITIONS: std::sync::LazyLock<Vec<(TransitionStyle,&'static str,svg::Handle)>> =
    std::sync::LazyLock::new(|| {
    use TransitionStyle::*;
    [
        (Fade, "Fade In / Out", include_bytes!("../../../assets/iconography/fade.svg").as_slice()),
        (Dissolve, "Dissolve", include_bytes!("../../../assets/iconography/dissolve.svg").as_slice()),
        (MatchCut, "Match Cut", include_bytes!("../../../assets/iconography/match-cut.svg").as_slice()),
        (Iris, "Iris", include_bytes!("../../../assets/iconography/iris.svg").as_slice()),
        (Wipe, "Wipe", include_bytes!("../../../assets/iconography/wipe.svg").as_slice()),
        (Passing, "Passing", include_bytes!("../../../assets/iconography/passing.svg").as_slice()),
        (WhipPan, "Whip Pan", include_bytes!("../../../assets/iconography/whip-pan.svg").as_slice()),
        (SmashCut, "Smash Cut", include_bytes!("../../../assets/iconography/smash-cut.svg").as_slice()),
        (JCut, "J-Cut / L-Cut", include_bytes!("../../../assets/iconography/j-cut-l-cut.svg").as_slice()),
        (PictureInPicture, "Picture-in-Picture", include_bytes!("../../../assets/iconography/picture-in-picture.svg").as_slice()),
        (TriangleWipe, "Triangle Wipe", include_bytes!("../../../assets/iconography/triangle-wipe.svg").as_slice()),
        (VWipe, "V-Wipe", include_bytes!("../../../assets/iconography/v-wipe.svg").as_slice()),
        (SawtoothWipe, "Sawtooth Wipe", include_bytes!("../../../assets/iconography/sawtooth-wipe.svg").as_slice()),
        (SpecialWipe, "Special Wipe", include_bytes!("../../../assets/iconography/special-wipe.svg").as_slice()),
        (ArrowheadWipe, "Arrowhead Wipe", include_bytes!("../../../assets/iconography/arrowhead-wipe.svg").as_slice()),
        (ShapeWipe, "Shape Wipe", include_bytes!("../../../assets/iconography/shape-wipe.svg").as_slice()),
        (RadialWipe, "Radial Wipe", include_bytes!("../../../assets/iconography/radial-wipe.svg").as_slice()),
        (MatrixWipe, "Matrix Wipe", include_bytes!("../../../assets/iconography/matrix-wipe.svg").as_slice()),
        (WaterfallWipe, "Waterfall Wipe", include_bytes!("../../../assets/iconography/waterfall-wipe.svg").as_slice()),
        (JpegImageWipe, "JPEG Image Wipe", include_bytes!("../../../assets/iconography/jpeg-image-wipe.svg").as_slice()),
        (CrossFade, "Cross Fade", include_bytes!("../../../assets/iconography/cross-fade.svg").as_slice()),
        (Pixelate, "Pixelate", include_bytes!("../../../assets/iconography/pixelate.svg").as_slice()),
        (CheckerBoard, "Checker Board", include_bytes!("../../../assets/iconography/checker-board.svg").as_slice()),
        (Slide, "Slide", include_bytes!("../../../assets/iconography/slide.svg").as_slice()),
        (Stretch, "Stretch", include_bytes!("../../../assets/iconography/stretch.svg").as_slice()),
        (RandomDissolve, "Random Dissolve", include_bytes!("../../../assets/iconography/random-dissolve.svg").as_slice()),
        (PictureArrange, "Picture Arrange", include_bytes!("../../../assets/iconography/picture-arrange.svg").as_slice()),
        (ChromaKeyColor, "Chroma Key Color", include_bytes!("../../../assets/iconography/chroma-key-color.svg").as_slice()),
        (NonRed, "Non Red", include_bytes!("../../../assets/iconography/non-red.svg").as_slice()),
        (Luminance, "Luminance", include_bytes!("../../../assets/iconography/luminance.svg").as_slice()),
        (Hue, "Hue", include_bytes!("../../../assets/iconography/hue.svg").as_slice()),
    ].into_iter().map(|(kind,label,bytes)| (kind,label,svg::Handle::from_memory(bytes))).collect()
});
/// CC-51. 24-unit stroke paths paired with text or tooltips by the caller.
pub fn glyph(id: &str) -> svg::Svg<'static> {
    if id=="Animation studio" {
        static ICON:std::sync::LazyLock<svg::Handle>=std::sync::LazyLock::new(||svg::Handle::from_memory(
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke-width="5">
            <defs><linearGradient id="o" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#075bff"/><stop offset="1" stop-color="#22f5ed"/></linearGradient></defs>
            <path d="M12 3a9 9 0 1 0 9 9" stroke="url(#o)"/><path d="M12 3a9 9 0 0 1 9 9" stroke="#91613e"/></svg>"##.as_slice()));
        return iced::widget::svg(ICON.clone());
    }
    if id=="Transitions" {
        static ICON:std::sync::LazyLock<svg::Handle>=std::sync::LazyLock::new(||svg::Handle::from_memory(
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="15.55" cy="8.45" r="7.7" fill="#ffa3ca"/><circle cx="8.45" cy="15.55" r="7.7" fill="#087bff"/><path d="M8 16L17 7M11 7H17V13" stroke="white" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" fill="none"/></svg>"##.as_slice()));
        return iced::widget::svg(ICON.clone());
    }
    let d = match id {
        "Camera straight"=>"M2 15H22 M2 13V17 M7 13V17 M12 13V17 M17 13V17 M22 13V17 M3 8H21L18 5",
        "Camera ease"=>"M2 15H22 M2 13V17 M4 13V17 M7 13V17 M12 13V17 M17 13V17 M20 13V17 M22 13V17 M3 9C15 9 9 4 21 4",
        "Camera spline"=>"M2 18C6 -4 18 28 22 6 M2 16V20 M10 12H14 M12 10V14 M22 4V8",
        "Camera circle"=>"M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12",
        "Camera square"=>"M4 4H20V20H4Z M17 17H22V22H17Z",
        "Camera rectangle"=>"M2 6H22V18H2Z M18 15H22V19H18Z",
        "Go to" => "M4 12H20 M13 5L20 12L13 19",
        "Keys" => "M2 5H22V19H2Z M5 9H6 M9 9H10 M13 9H14 M17 9H18 M5 12H6 M9 12H10 M13 12H14 M17 12H18 M8 15H16",
        "New" => "M5 3H14L19 8V21H5Z M14 3V8H19 M9 14H15 M12 11V17",
        "Save" => "M4 3H16L21 8V21H3V3Z M8 3V9H16V3 M8 21V14H16V21",
        "Save as" => "M9 21H3V3H16L20 7 M8 3V9H15V3 M12 18L20 10L23 13L15 21H12Z",
        "Copy" => "M8 8H20V21H8Z M4 16H3V3H15V4",
        "Paste" => "M8 5H4V21H20V5H16 M8 3H16V7H8Z M8 12H16 M8 16H13",
        "Trash" => "M3 6H21 M9 6V3H15V6 M5 6L7 21H17L19 6 M10 10V17 M14 10V17",
        "Layers" => "M2 8L12 3L22 8L12 13Z M2 12L12 17L22 12 M2 16L12 21L22 16",
        "Nudge" => "M2 12H22 M7 7L2 12L7 17 M17 7L22 12L17 17 M12 4V20",
        "Pause" => "M7 5V19 M17 5V19",
        "Stop" => "M5 5H19V19H5Z",
        "Previous" => "M5 5V19 M19 5L10 12L19 19Z",
        "Next" => "M19 5V19 M5 5L14 12L5 19Z",
        "In" => "M11 4H5V20H11 M9 12H21 M13 8L9 12L13 16",
        "Out" => "M13 4H19V20H13 M3 12H15 M11 8L15 12L11 16",
        "Search" => "M17 10A7 7 0 1 1 3 10A7 7 0 1 1 17 10 M15 15L21 21",
        "Book" => "M12 6Q7 3 2 5V19Q7 17 12 20Q17 17 22 19V5Q17 3 12 6V20",
        "Help" => "M22 12A10 10 0 1 1 2 12A10 10 0 1 1 22 12 M9 9C9 4 18 6 14 11L12 13V14 M12 17V17.3",
        "Check" => "M4 12L10 18L20 6",
        "Settings" => {
            "M2 6H8 M12 6H22 M2 18H13 M17 18H22 M2 12H4 M8 12H22 M8 4H12V8H8Z M13 16H17V20H13Z M4 10H8V14H4Z"
        }
        "Media" => "M4 4H10L12 7H21V20H3V4Z M3 10H21",
        "Text" => "M4 7V4H20V7M12 4V20M8 20H16",
        "Captions" => "M2 5H22V19H2Z M5 11H8 M12 11H19 M5 15H12 M15 15H19",
        "Focus" => {
            "M4 9V4H9 M15 4H20V9 M20 15V20H15 M9 20H4V15 M16 12A4 4 0 1 1 8 12A4 4 0 1 1 16 12Z"
        }
        "Background" => {
            "M3 4H21V20H3Z M3 17L9 11L14 16L17 13L21 17 M17 8A1 1 0 1 1 15 8A1 1 0 1 1 17 8"
        }
        "Video" => "M3 6H16V18H3Z M16 11L21 7V17L16 13",
        "Audio" => {
            "M8 17V6L20 3V15 M8 17A3 2.7 0 1 1 2 17A3 2.7 0 1 1 8 17 M20 15A3 2.7 0 1 1 14 15A3 2.7 0 1 1 20 15"
        }
        "Clean up" => {
            "M9 4L11 10L17 12L11 14L9 20L7 14L1 12L7 10Z M18 2V8M15 5H21 M19 16V21 M16.5 18.5H21.5"
        }
        "Select range" => "M7 3H3V21H7 M17 3H21V21H17 M8 7V17H16V7Z",
        "Move clip" => "M2 12H22 M7 7L2 12L7 17 M17 7L22 12L17 17",
        "Select" => "M4 3L20 12L13 13L10 20Z",
        "Pan" => {
            "M8 13V5Q10 2 11 5V11V3Q13 0 14 3V11V5Q17 3 17 6V12V9Q20 6 20 10V15Q19 22 13 22Q9 22 6 18L3 13Q3 10 6 12L8 14"
        }
        "Undo" => "M4 5V11H10 M4 11Q8 5 14 7Q20 8 20 18",
        "Redo" => "M20 5V11H14 M20 11Q16 5 10 7Q4 8 4 18",
        "Export" => "M5 12H3V20H21V12H19 M12 15V3L7 8M12 3L17 8",
        "Import" => "M5 14H3V20H21V14H19 M12 3V15L7 10M12 15L17 10",
        "Record" => "M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12 M15 12A3 3 0 1 1 9 12A3 3 0 1 1 15 12",
        "Play" => "M6 4L20 12L6 20Z",
        "Split" => {
            "M7 5A3 3 0 1 1 1 5A3 3 0 1 1 7 5M7 19A3 3 0 1 1 1 19A3 3 0 1 1 7 19M6 7L21 20M6 17L21 4"
        }
        "Volume" => "M3 9H7L12 5V19L7 15H3Z M15 8Q19 12 15 16M18 5Q25 12 18 19",
        "Full screen" => "M3 9V4H8 M16 4H21V9 M21 15V20H16 M8 20H3V15",
        "Exit full screen" => "M3 9H8V4 M16 4V9H21 M21 15H16V20 M8 20V15H3",
        "Close" => "M6 6L18 18M6 18L18 6",
        "Back" => "M15 5L8 12L15 19",
        "Snap" => "M4 4V13Q4 21 12 21Q20 21 20 13V4H15V13Q15 16 12 16Q9 16 9 13V4Z M4 8H9 M15 8H20",
        "Combine" => "M3 4H7C12 4 11 12 16 12H21M3 20H7C12 20 11 12 16 12M17 8L21 12L17 16",
        "Link" => "M9 15L15 9M8 11L5 14Q0 21 9 20L12 17M12 7L15 4Q24 2 20 10L17 13",
        "Tools" | "Graphic" => "M3 4H12V13H3Z M21 15A6 6 0 1 1 9 15A6 6 0 1 1 21 15",
        "Shape" => "M4 4H20V20H4Z",
        "Blur" => "M12 3C11 6 5 10 5 14A7 7 0 0 0 19 14C19 10 13 6 12 3Z",
        "Focus left" => "M4 3V21 M8 6H20V10H8Z M8 14H15V18H8Z",
        "Focus center" => "M12 3V21 M3 6H21V10H3Z M6 14H18V18H6Z",
        "Focus right" => "M20 3V21 M4 6H16V10H4Z M9 14H16V18H9Z",
        "Measure" => "M3 8H21V16H3Z M7 8V12M12 8V11M17 8V12",
        "More" => "M5 9L12 16L19 9",
        _ => "M5 12H19M12 5V19",
    };
    let tone = match id {
        "Record" => "#ff867b",
        "Clean up" => "#ffdc60",
        _ => "#e0ecf8",
    };
    // CC-48. The finite set of path/color pairs is shared by all pages.
    thread_local! {
        static ICONS: std::cell::RefCell<std::collections::HashMap<(&'static str, &'static str), svg::Handle>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let handle = ICONS.with_borrow_mut(|icons| {
        icons.entry((d, tone)).or_insert_with(|| {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{d}" stroke="{tone}" stroke-width="1.7" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
            );
            svg::Handle::from_memory(svg.into_bytes())
        }).clone()
    });
    iced::widget::svg(handle)
        .style(|theme: &iced::Theme, _| svg::Style {
            color: (theme.palette().background == iced::Color::BLACK)
                .then_some(theme.palette().text),
        })
        .width(18)
        .height(18)
}
