# Harmonic motion | Content Creator Pro | ManimGL 1.7.2
# Four six-second scenes. No external images, fonts, audio or LaTeX.
from manimlib import *
import numpy as np


class HarmonicMotion(Scene):
    def construct(self):
        self.chapter_01_waves()
        self.chapter_02_phase()
        self.chapter_03_knot()
        self.chapter_04_orbit()

    def chapter_01_waves(self):
        self.sky()
        self.ribbons = self.curves(0, 0)
        self.add(self.ribbons)
        for step in range(1, 16):
            self.play(Transform(self.ribbons, self.curves(0, step * 0.4)),
                      run_time=0.4, rate_func=linear)

    def chapter_02_phase(self):
        self.play(Transform(self.ribbons, self.curves(1, 1.2)), run_time=1.2)
        for step in range(4, 16):
            self.play(Transform(self.ribbons, self.curves(1, step * 0.4)),
                      run_time=0.4, rate_func=linear)

    def chapter_03_knot(self):
        self.play(Transform(self.ribbons, self.curves(2, 1.2)), run_time=1.2)
        for step in range(4, 16):
            self.play(Transform(self.ribbons, self.curves(2, step * 0.4)),
                      run_time=0.4, rate_func=linear)

    def chapter_04_orbit(self):
        self.play(Transform(self.ribbons, self.curves(3, 1.2)), run_time=1.2)
        for step in range(4, 16):
            self.play(Transform(self.ribbons, self.curves(3, step * 0.4)),
                      run_time=0.4, rate_func=linear)

    def sky(self):
        self.add(Rectangle(width=16, height=9, stroke_width=0,
                           fill_color="#060D21", fill_opacity=1))
        for x, y, hue, strength in [
            (-2.6, -1.0, "#1585AA", 0.39),
            (2.4, 1.8, "#694DCE", 0.51),
            (6.5, -2.8, "#BD508B", 0.30),
        ]:
            self.add(GlowDot([x, y, 0], radius=7.2, color=hue,
                             opacity=strength, glow_factor=1.6))
        n = np.arange(520)
        pts = np.column_stack((
            (np.sin(n * 195.345) * 321.455 % 1 - 0.5) * 14.3,
            (0.5 - np.cos(n * 431.55) * 952.11 % 1) * 8,
            np.zeros_like(n)))
        stars = DotCloud(pts, color="#C7E4FF", opacity=0.65)
        stars.set_radii(0.006 + 0.016 * np.abs(np.sin(n * 12.55)) ** 8)
        self.add(stars)
        for j in range(3):
            ring = Ellipse(width=9.6 + j * 1.52, height=3.04 + j * 1.0)
            ring.rotate(0.35 - 0.28 * j)
            self.add(ring.set_stroke("#BBD8FF", width=1, opacity=0.16))

    def curves(self, chapter, phase):
        # Project the same three-dimensional knot as the Studio concept.
        # Sample all strands together, then interpolate matching vertices.
        count = 46
        v = np.linspace(0, TAU, 193)[None, :]
        u = np.linspace(0, 1, count)[:, None]
        d = u - 0.5
        if chapter == 0:
            x = (v / PI - 1) * 1.75 + 0 * d
            pair = np.arange(count)[:, None] % 2
            y = np.sin(v * 1.6 + phase * 1.4 + pair * 2.1 + d * 0.75) * 0.55 + d * 0.45
        elif chapter == 1:
            a = 6 * v + phase + d * 0.8
            x = (v / PI - 1) * 1.6 + 0.26 * np.cos(a)
            y = np.sin(a) * (0.45 + 0.22 * np.cos(1.5 * v)) + x * 0.16 + d * 0.35
        elif chapter == 2:
            b = 3 * v + phase * 0.36
            a = u * TAU + phase * 0.3 + v * 2
            r = 0.94 + 0.41 * np.cos(b) + d * 0.36 * np.cos(3 * v + phase) + 0.085 * np.cos(a)
            q = 2 * v + phase * 0.24 + d * 0.25
            z = 0.56 * np.sin(b) + d * 0.44 * np.sin(3 * v + phase) + 0.11 * np.sin(a)
            depth = r * np.sin(q) * 0.56 - z * 0.83
            x = r * np.cos(q) * 1.11 / (1 - depth * 0.15)
            y = (r * np.sin(q) * 0.83 + z * 0.58) / (1 - depth * 0.15)
        else:
            x = 1.46 * np.cos(v) * np.cos(d * 1.6) + 0.47 * np.sin(v) * np.sin(d * 3 + phase)
            y = 1.18 * np.sin(v) * np.sin(d * 2.9 + phase * 0.4) + 0.38 * np.cos(v) * np.cos(d + phase)
        colors = [
            ["#88FFBA", "#14E5EF", "#2D90FF", "#9A8AFF"],
            ["#4BEEFF", "#8367FF", "#FF69BF", "#FFB36B"],
            ["#4BEEFF", "#8367FF", "#FF69BF", "#FFB36B"],
            ["#FFBF69", "#FF5F40", "#FF437C", "#AC50FF"],
        ][chapter]
        palette = np.array([color_to_rgb(hue) for hue in colors])
        slope = np.clip((x * 2.72 - y * 1.21 + 4.65) / 8.86, 0, 1)
        rgb = np.stack([np.interp(slope, [0, 1/3, 2/3, 1], channel)
                        for channel in palette.T], axis=-1)
        points = 2.36 * np.stack([x, -y, np.zeros_like(x)], axis=-1)
        glow, lines, highlights = VGroup(), VGroup(), VGroup()
        for j in range(count):
            bright = j % 8 == 0
            strand = VMobject().set_points_as_corners(points[j])
            strand.set_stroke(width=2.0 if bright else 1.1, opacity=0.94 if bright else 0.49)
            stroke = strand.data["stroke_rgba"]
            stroke[::2, :3] = rgb[j]
            stroke[1::2, :3] = 0.5 * (rgb[j, :-1] + rgb[j, 1:])
            if bright:
                glow.add(strand.copy().set_stroke(width=15, opacity=0.11))
                light = strand.copy().set_stroke(width=1.65, opacity=0.92)
                light.data["stroke_rgba"][:, :3] = 0.46 * stroke[:, :3] + 0.54
                highlights.add(light)
            lines.add(strand)
        return VGroup(glow, lines, highlights)
