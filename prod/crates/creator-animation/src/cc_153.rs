//! CC-153 · Qualify the independent Manim Community adapter
//! Assignment: planning/tickets/CC-153.md
//! Prerequisites: CC-148, CC-149, CC-150, CC-151

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-153 · Qualify the independent Manim Community adapter
///
/// Community Edition uses its own manim namespace, output profiles and software renderer.
///
/// A supported CPU scene renders offline with no model or discrete GPU and incompatible code gets an actionable diagnostic.
///
/// # Implementation checklist
/// - [ ] `CC-153.01` Use independent environment pins and CLI discovery.
/// - [ ] `CC-153.02` Qualify the CPU-capable renderer.
/// - [ ] `CC-153.03` Verify transparent and image sequence output where supported.
/// - [ ] `CC-153.04` Route optional TeX dependencies through the manager.
/// - [ ] `CC-153.05` Require explicit engine choice and report incompatibilities.
///
/// # Required behavior and failure handling
/// Render a transparent diagram in software, then feed a GL-only scene. Confirm clear failure without changing the selected engine or source.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub(crate) fn render_pinned_manim_community(
    ctx: &TaskContext,
    request: &SceneRequest,
    policy: &IsolationPolicy,
    runtime: &std::path::Path,
    source_dir: Option<&std::path::Path>,
    active: &str,
    raw: &std::path::Path,
) -> Result<(), Failure> {
    use crate::cc_152::{Invocation, run};
    let unsupported =
        Failure::Unavailable("Manim Community 0.22.1 with Cairo and transparent MOV is required.");
    if !matches!(request.pin.engine, SceneEngine::ManimCommunity)
        || request.pin.version != "0.22.1"
        || request.pin.pin_id != "manim-0.22.1"
    {
        return Err(unsupported);
    }
    let python = "/runtime/bin/python3.13";
    let Some(source_dir) = source_dir else {
        let probe = raw.with_file_name("community-help");
        run(
            ctx,
            policy,
            &Invocation {
                stage: "community-probe",
                args: &[python, "-IB", "-c", r#"import av, manim
from manim.renderer.cairo_renderer import CairoRenderer
from manim.__main__ import main
if manim.__version__ != "0.22.1":
    raise SystemExit(1)
with manim.tempconfig(dict(renderer="cairo", pixel_width=8, pixel_height=8, transparent=True)):
    renderer = CairoRenderer()
    camera = renderer.camera
    camera.pixel_array.fill(0)
    context = camera.get_cairo_context(camera.pixel_array)
    context.set_source_rgba(1, 1, 1, 0.5)
    context.paint()
    context.get_target().flush()
    pixels = renderer.get_frame()
    if pixels.shape != (8,8,4) or not (127 <= int(pixels[0,0,3]) <= 128):
        raise SystemExit(1)
    av.codec.Codec("qtrle","w")
main(["render","--help"])"#],
                runtime: Some(runtime),
                input: None,
                output: &probe,
                max_output: 1 << 20,
                failure: "Cannot start Manim Community with CPU Cairo, RGBA and the QTRLE encoder.",
            },
        )?;
        let help = std::fs::read_to_string(probe).map_err(|_| unsupported.clone())?;
        if [
            "--renderer",
            "cairo",
            "--format",
            "mov",
            "--transparent",
            "--fps",
            "--resolution",
        ]
        .iter()
        .any(|flag| !help.contains(flag))
        {
            return Err(unsupported);
        }
        return Ok(());
    };
    // Load user code only inside the isolated worker. Set project output
    // parameters after module-level config, without rewriting the source.
    let bootstrap = r#"import sys, pathlib, os
import manim, numpy as np
from PIL import Image
# Only the authenticated runtime image can supply the TeX tools and font tree.
tex = pathlib.Path(sys.prefix) / "tex" / "bin"
suffix = ".exe" if os.name == "nt" else ""
if all((tex / (name + suffix)).is_file() for name in ("latex", "dvisvgm")):
    os.environ["TEXMFCNF"] = (tex.parent / "texmf-dist/web2c").as_posix()
    os.environ["PATH"] = str(tex) + os.pathsep + os.environ["PATH"]

from manim.utils.module_ops import get_module
if manim.__version__ != "0.22.1": raise RuntimeError("Wrong Manim version")
path, name, w, h, fps, mode = sys.argv[1:]
work = str(pathlib.Path.cwd())
sys.path.append(str(pathlib.Path(path).parent))
scene = getattr(get_module(pathlib.Path(path)), name)
with manim.tempconfig(dict(renderer="cairo", input_file=path, output_file="scene",
        media_dir=work, video_dir=work, format="mov", transparent=True,
        pixel_width=int(w), pixel_height=int(h), frame_rate=int(fps),
        disable_caching=True, preview=False, progress_bar="none", verbosity="ERROR")):
    expected = 0
    if mode == "whole":
        with manim.tempconfig(dict(dry_run=True)):
            plan = scene(skip_animations=True)
            plan.render()
            expected = round(plan.renderer.time * int(fps))
            del plan
    from manim.renderer.cairo_renderer import CairoRenderer
    add = CairoRenderer.add_frame
    def report(renderer, frame, num_frames=1):
        if renderer.skip_animations:
            return
        if frame.dtype != np.uint8 or frame.shape != (int(h), int(w), 4):
            raise RuntimeError("Expected an RGBA Cairo frame matching the project dimensions")
        # Cairo ARGB32 carries associated color. The movie and sequence
        # contracts both require straight RGBA, including antialiased edges.
        if frame[:,:,3].min() != 255:
            pixels = Image.frombytes("RGBa", (int(w), int(h)), frame.tobytes())
            frame = np.asarray(pixels.convert("RGBA"))
        add(renderer, frame, num_frames)
        renderer.nx_frames = getattr(renderer, "nx_frames", 0) + num_frames
        count = renderer.nx_frames
        if count == 1 or count % 4 == 0 or num_frames > 1:
            print(f"\nNX_FRAME {count} {expected}", file=sys.stderr, flush=True)
    CairoRenderer.add_frame = report
    instance = scene()
    if not isinstance(instance.renderer, CairoRenderer):
        raise RuntimeError("Use a Manim Community Cairo scene")
    instance.render()"#;
    let rate = request.target.fps;
    let fps = (rate.numerator.get() as f64 / rate.denominator.get() as f64).round() as u32;
    run(
        ctx,
        policy,
        &Invocation {
            stage: "community-render",
            args: &[
                "/bin/sh",
                "-c",
                r#""$@" >&2 && exec /usr/bin/cat /work/scene.mov"#,
                "render",
                python,
                "-IB",
                "-c",
                bootstrap,
                &format!("/src/{active}"),
                &request.scene_id,
                &request.target.width.to_string(),
                &request.target.height.to_string(),
                &fps.to_string(),
                if policy.segment.is_some() {
                    "segment"
                } else {
                    "whole"
                },
            ],
            runtime: Some(runtime),
            input: Some(source_dir),
            output: raw,
            max_output: policy.budget.scratch_bytes,
            failure: "Manim Community could not render this scene. Use Cairo methods. For TeX, select a managed runtime with latex and dvisvgm or use Text.",
        },
    )
}
