#########################
##     TEST SCRIPT  A  ##
#########################

```
from manimlib import *
import numpy as np


# ============================================================
# AKTIVER — WORLD ENGINE
# Business Knowledge Alignment and Automated Reasoning
# ManimGL / OpenGL
# ============================================================


class BusinessReasoning(Scene):

    BG = "#0B1018"
    PANEL = "#141E2C"
    WHITE_TXT = "#F2F5FA"
    MUTED = "#9BAABD"

    BLUE = "#559CFF"
    CYAN = "#36D9E8"
    PURPLE = "#A78BFA"
    GREEN = "#42DDA0"
    GOLD = "#FFC66D"
    RED = "#FF7373"

    FONT = "DejaVu Sans"

    # ========================================================
    # VISUAL COMPONENTS
    # ========================================================

    def point(self, x, y):
        return np.array([x, y, 0.0])

    def label(self, value, size=28, color=None, max_width=12.8):

        mob = Text(
            value,
            font=self.FONT,
            font_size=size,
            color=color or self.WHITE_TXT
        )

        if mob.get_width() > max_width:
            mob.set_width(max_width)

        return mob

    def card(
        self,
        title,
        description,
        x,
        y,
        width=3.2,
        height=1.15,
        color=None
    ):

        accent = color or self.CYAN

        box = RoundedRectangle(
            width=width,
            height=height,
            corner_radius=0.12,
            stroke_color=accent,
            stroke_width=2,
            fill_color=self.PANEL,
            fill_opacity=1
        )

        title_text = self.label(
            title,
            27,
            accent,
            width - 0.35
        )

        body_text = self.label(
            description,
            21,
            self.WHITE_TXT,
            width - 0.35
        )

        content = VGroup(
            title_text,
            body_text
        )

        content.arrange(DOWN, buff=0.13)

        if content.get_height() > height - 0.24:
            content.set_height(height - 0.24)

        content.move_to(box.get_center())

        group = VGroup(box, content)
        group.move_to(self.point(x, y))

        return group

    def arrow(self, start, end, color=None):

        return Arrow(
            start,
            end,
            buff=0.06,
            stroke_width=3,
            color=color or self.CYAN
        )

    def header(self, title, subtitle):

        heading = self.label(
            title,
            44,
            self.WHITE_TXT,
            13.0
        )

        heading.move_to(UP * 3.40)

        footer = self.label(
            subtitle,
            25,
            self.MUTED,
            12.8
        )

        footer.move_to(DOWN * 3.40)

        return VGroup(heading, footer)

    def show_header(self, title, subtitle):

        group = self.header(title, subtitle)

        self.play(
            FadeIn(group),
            run_time=0.65
        )

        return group

    def fade_objects(self, *objects):

        self.play(
            *[FadeOut(obj) for obj in objects],
            run_time=0.65
        )

    def pulse(self, start, end, color=None):

        dot = Dot(
            point=start,
            radius=0.065,
            color=color or self.CYAN
        )

        path = Line(start, end)

        return Succession(
            FadeIn(dot, run_time=0.08),
            MoveAlongPath(dot, path, run_time=0.8),
            FadeOut(dot, run_time=0.08)
        )

    def reveal_cards(self, cards, duration=1.5):

        self.play(
            LaggedStart(
                *[FadeIn(card) for card in cards],
                lag_ratio=0.20
            ),
            run_time=duration
        )

    # ========================================================
    # SCENE 1 — DISCONNECTED BUSINESS DATA
    # ========================================================

    def raw_data(self):

        heading = self.show_header(
            "Your Business Contains a World of Knowledge",
            "Valuable information is scattered across "
            "documents, applications and business systems."
        )

        sources = [

            self.card(
                "Documents",
                "Contracts and agreements",
                -4.95, 2.0,
                color=self.BLUE
            ),

            self.card(
                "Spreadsheets",
                "Orders and inventory",
                -4.95, 0.65,
                color=self.BLUE
            ),

            self.card(
                "Communications",
                "Emails and messages",
                -4.95, -0.70,
                color=self.BLUE
            ),

            self.card(
                "Business Systems",
                "Databases, CRM and APIs",
                -4.95, -2.05,
                color=self.BLUE
            )

        ]

        engine = self.card(
            "World Engine",
            "Discover business meaning",
            0, 0,
            width=3.5,
            height=2.0,
            color=self.CYAN
        )

        facts = [

            self.card(
                "Customer Order",
                "Order #482",
                4.95, 1.55,
                color=self.GREEN
            ),

            self.card(
                "Delivery Commitment",
                "Promised: Tuesday",
                4.95, 0,
                color=self.GREEN
            ),

            self.card(
                "Supplier Shipment",
                "Expected arrival: Thursday",
                4.95, -1.55,
                color=self.GREEN
            )

        ]

        inbound = [
            self.arrow(
                source.get_right(),
                engine.get_left(),
                self.BLUE
            )
            for source in sources
        ]

        outbound = [
            self.arrow(
                engine.get_right(),
                fact.get_left(),
                self.CYAN
            )
            for fact in facts
        ]

        self.reveal_cards(sources, 1.8)

        self.play(
            FadeIn(engine),
            run_time=0.8
        )

        self.play(
            *[FadeIn(arrow) for arrow in inbound],
            run_time=0.7
        )

        # Animate information flowing into the World Engine.

        for _ in range(2):

            self.play(
                AnimationGroup(
                    *[
                        self.pulse(
                            source.get_right(),
                            engine.get_left(),
                            self.BLUE
                        )
                        for source in sources
                    ],
                    lag_ratio=0.15
                ),
                run_time=1.2
            )

        self.play(
            Indicate(engine),
            run_time=0.8
        )

        self.play(
            *[FadeIn(arrow) for arrow in outbound],
            run_time=0.6
        )

        self.play(
            AnimationGroup(
                *[
                    self.pulse(
                        engine.get_right(),
                        fact.get_left(),
                        self.GREEN
                    )
                    for fact in facts
                ],
                lag_ratio=0.15
            ),
            run_time=1.2
        )

        self.reveal_cards(facts)

        self.wait(2.5)

        self.fade_objects(
            heading,
            engine,
            *sources,
            *inbound,
            *outbound,
            *facts
        )

    # ========================================================
    # SCENE 2 — UPPER AND LOWER ONTOLOGY ALIGNMENT
    # ========================================================

    def ontology_alignment(self):

        heading = self.show_header(
            "Give Information a Shared Meaning",
            "Connect industry-specific knowledge to a "
            "consistent understanding of the world."
        )

        # Upper ontology: concepts shared across industries.

        upper_title = self.label(
            "UPPER-BOUND ONTOLOGY",
            25,
            self.PURPLE,
            3.0
        )

        upper_subtitle = self.label(
            "Universal understanding",
            19,
            self.MUTED,
            3.0
        )

        upper_label = VGroup(
            upper_title,
            upper_subtitle
        )

        upper_label.arrange(DOWN, buff=0.15)
        upper_label.move_to(self.point(-5.25, 1.45))

        # Lower ontology: domain-specific business knowledge.

        lower_title = self.label(
            "LOWER-BOUND ONTOLOGY",
            25,
            self.CYAN,
            3.0
        )

        lower_subtitle = self.label(
            "Industry-specific knowledge",
            19,
            self.MUTED,
            3.0
        )

        lower_label = VGroup(
            lower_title,
            lower_subtitle
        )

        lower_label.arrange(DOWN, buff=0.15)
        lower_label.move_to(self.point(-5.25, -1.20))

        upper = [

            self.card(
                "Information Record",
                "What the business knows",
                0.10, 1.45,
                width=3.8,
                color=self.PURPLE
            ),

            self.card(
                "Business Activity",
                "What the business does",
                4.85, 1.45,
                width=3.0,
                color=self.PURPLE
            )

        ]

        lower = [

            self.card(
                "Customer Order",
                "Order information",
                -1.60, -1.20,
                width=2.85,
                color=self.CYAN
            ),

            self.card(
                "Delivery Commitment",
                "Promised delivery",
                1.65, -1.20,
                width=2.85,
                color=self.CYAN
            ),

            self.card(
                "Shipment",
                "Movement of goods",
                4.85, -1.20,
                width=2.85,
                color=self.CYAN
            )

        ]

        self.play(FadeIn(lower_label))

        self.reveal_cards(lower, 1.6)

        self.wait(1)

        self.play(FadeIn(upper_label))

        self.reveal_cards(upper, 1.5)

        connections = [

            self.arrow(
                lower[0].get_top(),
                upper[0].get_bottom() + LEFT * 0.85,
                self.PURPLE
            ),

            self.arrow(
                lower[1].get_top(),
                upper[0].get_bottom() + RIGHT * 0.85,
                self.PURPLE
            ),

            self.arrow(
                lower[2].get_top(),
                upper[1].get_bottom(),
                self.PURPLE
            )

        ]

        self.play(
            LaggedStart(
                *[FadeIn(link) for link in connections],
                lag_ratio=0.25
            ),
            run_time=1.5
        )

        self.play(
            AnimationGroup(
                self.pulse(
                    lower[0].get_top(),
                    upper[0].get_bottom() + LEFT * 0.85,
                    self.PURPLE
                ),
                self.pulse(
                    lower[1].get_top(),
                    upper[0].get_bottom() + RIGHT * 0.85,
                    self.PURPLE
                ),
                self.pulse(
                    lower[2].get_top(),
                    upper[1].get_bottom(),
                    self.PURPLE
                ),
                lag_ratio=0.15
            ),
            run_time=1.5
        )

        insight = self.label(
            "Different sources. Different terminology. "
            "One consistent meaning.",
            29,
            self.GREEN,
            12.5
        )

        insight.move_to(DOWN * 2.45)

        self.play(
            FadeIn(insight),
            run_time=0.8
        )

        self.wait(3.0)

        self.fade_objects(
            heading,
            upper_label,
            lower_label,
            insight,
            *upper,
            *lower,
            *connections
        )

    # ========================================================
    # SCENE 3 — BUILD CONNECTED KNOWLEDGE
    # ========================================================

    def connected_knowledge(self):

        heading = self.show_header(
            "Build a Connected World of Knowledge",
            "Understand relationships across independent "
            "business systems and information sources."
        )

        promise = self.card(
            "Delivery Commitment",
            "Promised: Tuesday",
            -4.8, 1.2,
            width=3.5,
            height=1.4,
            color=self.BLUE
        )

        order = self.card(
            "Customer Order",
            "Order #482",
            0, 1.2,
            width=3.0,
            height=1.4,
            color=self.CYAN
        )

        shipment = self.card(
            "Supplier Shipment",
            "Expected arrival: Thursday",
            4.8, 1.2,
            width=3.5,
            height=1.4,
            color=self.BLUE
        )

        left_arrow = self.arrow(
            order.get_left(),
            promise.get_right(),
            self.CYAN
        )

        right_arrow = self.arrow(
            order.get_right(),
            shipment.get_left(),
            self.CYAN
        )

        left_description = self.label(
            "has promise",
            18,
            self.MUTED,
            1.45
        )

        left_description.next_to(
            left_arrow, UP, buff=0.18
        )

        right_description = self.label(
            "depends on",
            18,
            self.MUTED,
            1.45
        )

        right_description.next_to(
            right_arrow, UP, buff=0.18
        )

        provenance = [

            self.label(
                "Source: Customer contract",
                19,
                self.MUTED,
                3.5
            ).next_to(promise, DOWN, buff=0.22),

            self.label(
                "Source: Order management system",
                19,
                self.MUTED,
                3.0
            ).next_to(order, DOWN, buff=0.22),

            self.label(
                "Source: Supplier email",
                19,
                self.MUTED,
                3.5
            ).next_to(shipment, DOWN, buff=0.22)

        ]

        self.play(FadeIn(order))

        self.play(
            FadeIn(promise),
            FadeIn(shipment),
            run_time=1.0
        )

        self.play(
            FadeIn(left_arrow),
            FadeIn(right_arrow),
            FadeIn(left_description),
            FadeIn(right_description),
            run_time=1.0
        )

        self.play(
            *[FadeIn(item) for item in provenance],
            run_time=0.9
        )

        # Animated signals demonstrate connected knowledge.

        self.play(
            AnimationGroup(
                self.pulse(
                    order.get_left(),
                    promise.get_right(),
                    self.CYAN
                ),
                self.pulse(
                    order.get_right(),
                    shipment.get_left(),
                    self.CYAN
                ),
                lag_ratio=0.15
            ),
            run_time=1.5
        )

        insight = self.label(
            "Three independent sources. "
            "One connected understanding of the business.",
            29,
            self.GREEN
        )

        insight.move_to(DOWN * 1.5)

        self.play(FadeIn(insight))

        self.wait(3)

        self.fade_objects(
            heading,
            insight
        )

        # Preserve the knowledge graph for the reasoning scene.

        self.knowledge_graph = [

            promise,
            order,
            shipment,
            left_arrow,
            right_arrow,
            left_description,
            right_description,
            *provenance

        ]

        self.promise_node = promise
        self.shipment_node = shipment
        self.order_node = order

    # ========================================================
    # SCENE 4 — BUSINESS REASONING
    # ========================================================

    def business_reasoning(self):

        heading = self.show_header(
            "Discover What the Business Needs to Know",
            "Reasoning connects facts to discover conclusions "
            "that no individual source provides."
        )

        self.play(
            Indicate(self.promise_node),
            Indicate(self.shipment_node),
            run_time=1.2
        )

        # A reasoning operation combines facts and a business rule.

        rule = self.card(
            "Business Rule",
            "If required goods arrive after the customer "
            "delivery deadline, flag the order.",
            0, -0.75,
            width=9.5,
            height=1.15,
            color=self.GOLD
        )

        self.play(
            FadeIn(rule),
            run_time=0.9
        )

        self.wait(1)

        self.play(
            Indicate(rule),
            run_time=1
        )

        result = self.card(
            "ORDER #482 IS AT RISK",
            "Required goods arrive two days after "
            "the promised delivery date.",
            0, -2.25,
            width=9.5,
            height=1.15,
            color=self.RED
        )

        connection = self.arrow(
            rule.get_bottom(),
            result.get_top(),
            self.GOLD
        )

        self.play(
            FadeIn(connection),
            run_time=0.5
        )

        self.play(
            FadeIn(result),
            run_time=0.9
        )

        self.play(
            Indicate(result),
            run_time=1.1
        )

        self.wait(3)

        self.fade_objects(
            heading,
            rule,
            result,
            connection,
            *self.knowledge_graph
        )

    # ========================================================
    # SCENE 5 — AUTOMATED BUSINESS ACTION
    # ========================================================

    def automated_action(self):

        heading = self.show_header(
            "Turn Business Reasoning into Automated Action",
            "Identify problems earlier and initiate "
            "the appropriate business response."
        )

        risk = self.card(
            "Delivery Risk Detected",
            "Customer order #482",
            0, 1.85,
            width=5.8,
            height=1.25,
            color=self.RED
        )

        actions = [

            self.card(
                "Notify",
                "Alert fulfillment team",
                -4.7, -0.35,
                width=3.7,
                height=1.35,
                color=self.CYAN
            ),

            self.card(
                "Investigate",
                "Identify alternate suppliers",
                0, -0.35,
                width=3.7,
                height=1.35,
                color=self.CYAN
            ),

            self.card(
                "Communicate",
                "Prepare customer notification",
                4.7, -0.35,
                width=3.7,
                height=1.35,
                color=self.CYAN
            )

        ]

        links = [
            self.arrow(
                risk.get_bottom(),
                action.get_top(),
                self.GOLD
            )
            for action in actions
        ]

        self.play(FadeIn(risk))

        self.play(
            LaggedStart(
                *[FadeIn(a) for a in links],
                lag_ratio=0.20
            ),
            run_time=1.2
        )

        self.play(
            AnimationGroup(
                *[
                    self.pulse(
                        risk.get_bottom(),
                        action.get_top(),
                        self.GOLD
                    )
                    for action in actions
                ],
                lag_ratio=0.2
            ),
            run_time=1.5
        )

        self.reveal_cards(actions)

        outcome = self.label(
            "Act before a potential problem becomes "
            "a business disruption.",
            30,
            self.GREEN
        )

        outcome.move_to(DOWN * 2.25)

        self.play(FadeIn(outcome))

        self.wait(3.0)

        self.fade_objects(
            heading,
            risk,
            outcome,
            *actions,
            *links
        )

    # ========================================================
    # SCENE 6 — BUSINESS VALUE
    # ========================================================

    def business_value(self):

        heading = self.show_header(
            "Transform Knowledge into Decision Advantage",
            "Move beyond searching for information. "
            "Understand it, reason with it and act on it."
        )

        benefits = [

            self.card(
                "Greater Accuracy",
                "Decisions grounded in connected facts",
                -3.15, 1.25,
                width=5.7,
                height=1.5,
                color=self.CYAN
            ),

            self.card(
                "Proactive Decisions",
                "Discover emerging risks and opportunities",
                3.15, 1.25,
                width=5.7,
                height=1.5,
                color=self.GREEN
            ),

            self.card(
                "Intelligent Automation",
                "Initiate actions based on business conditions",
                -3.15, -0.75,
                width=5.7,
                height=1.5,
                color=self.PURPLE
            ),

            self.card(
                "Traceability",
                "Understand the evidence behind conclusions",
                3.15, -0.75,
                width=5.7,
                height=1.5,
                color=self.GOLD
            )

        ]

        self.reveal_cards(benefits, 2.5)

        process = self.label(
            "Raw Data  →  Knowledge  →  Reasoning  →  Action",
            32,
            self.WHITE_TXT
        )

        process.move_to(DOWN * 2.30)

        self.play(
            Write(process),
            run_time=1.8
        )

        self.wait(4)

        self.fade_objects(
            heading,
            process,
            *benefits
        )

    # ========================================================
    # SCENE 7 — CLOSING
    # ========================================================

    def closing(self):

        brand = self.label(
            "Aktiver",
            80,
            self.WHITE_TXT
        )

        product = self.label(
            "World Engine™",
            45,
            self.CYAN
        )

        tagline = self.label(
            "Intelligence when it matters most.",
            32,
            self.MUTED
        )

        website = self.label(
            "www.aktiver.ai",
            23,
            self.MUTED
        )

        closing_group = VGroup(
            brand,
            product,
            tagline,
            website
        )

        closing_group.arrange(
            DOWN,
            buff=0.38
        )

        closing_group.move_to(ORIGIN)

        self.play(
            FadeIn(brand),
            run_time=0.9
        )

        self.play(
            FadeIn(product),
            run_time=0.8
        )

        self.play(
            FadeIn(tagline),
            run_time=0.8
        )

        self.play(
            FadeIn(website),
            run_time=0.7
        )

        self.wait(3.0)

    # ========================================================
    # MAIN SCENE
    # ========================================================

    def construct(self):

        # Background rectangle avoids dependence on
        # Community Edition camera configuration.

        background = Rectangle(
            width=FRAME_WIDTH + 1,
            height=FRAME_HEIGHT + 1,
            stroke_width=0,
            fill_color=self.BG,
            fill_opacity=1
        )

        background.move_to(ORIGIN)

        self.add(background)

        self.raw_data()

        self.ontology_alignment()

        self.connected_knowledge()

        self.business_reasoning()

        self.automated_action()

        self.business_value()

        self.closing()
```

#########################
##     TEST SCRIPT  B  ##
#########################

```
from manimlib import *
import numpy as np


# ============================================================
# NEXYRA CONTENT CREATOR PRO
#
# The Mathematics of High-Performance Media Processing
#
# ManimGL — OpenGL
#
# A visual explanation of:
#   - Sharding
#   - Parallel processing
#   - Temporal indexing
#   - Binary search
#   - Pipelining
#   - Memory mapping
#   - Vectorized computation
#   - Caching
#   - Near-real-time media processing
#
# No external assets or LaTeX required.
# ============================================================


class NexyraHPCExplained(Scene):

    # --------------------------------------------------------
    # ART DIRECTION
    # --------------------------------------------------------

    BG = "#050608"
    WHITE = "#F0F1F5"
    MUTED = "#89919D"
    DARK = "#23303B"

    CYAN = "#58C9E8"
    BLUE = "#508DDA"
    GREEN = "#83D475"
    PURPLE = "#B397E8"
    YELLOW = "#F5D76E"
    RED = "#EE7777"

    SHARDS = [
        "#58C9E8",
        "#508DDA",
        "#83D475",
        "#B397E8"
    ]

    SERIF = "DejaVu Serif"
    SANS = "DejaVu Sans"

    # --------------------------------------------------------
    # REUSABLE VISUAL COMPONENTS
    # --------------------------------------------------------

    def p(self, x, y):

        return np.array([x, y, 0.0])

    def text(
        self,
        value,
        size=32,
        color=None,
        width=12.8,
        serif=False
    ):

        obj = Text(
            value,
            font=self.SERIF if serif else self.SANS,
            font_size=size,
            color=color or self.WHITE
        )

        if obj.get_width() > width:
            obj.set_width(width)

        return obj

    def at(
        self,
        value,
        x,
        y,
        size=32,
        color=None,
        width=12.8,
        serif=False
    ):

        return self.text(
            value,
            size,
            color,
            width,
            serif
        ).move_to(self.p(x, y))

    def title(self, value):

        return self.at(
            value,
            0, 3.40,
            48,
            self.WHITE,
            13.0,
            serif=True
        )

    def caption(self, value):

        return self.at(
            value,
            0, -3.40,
            25,
            self.MUTED,
            13.0
        )

    def line(
        self,
        start,
        end,
        color=None,
        width=2
    ):

        return Line(
            start,
            end,
            color=color or self.MUTED,
            stroke_width=width
        )

    def arrow(self, start, end, color=None):

        return Arrow(
            start,
            end,
            buff=0.08,
            color=color or self.CYAN,
            stroke_width=2.5
        )

    def rectangle(
        self,
        width,
        height,
        color,
        opacity=0.15,
        stroke=1.5
    ):

        return Rectangle(
            width=width,
            height=height,
            fill_color=color,
            fill_opacity=opacity,
            stroke_color=color,
            stroke_width=stroke
        )

    def change_text(self, obj, replacement, duration=0.7):

        self.play(
            Transform(obj, replacement),
            run_time=duration
        )

    def wave(
        self,
        width=12,
        height=1.4,
        phase=0,
        color=None,
        samples=140
    ):

        xs = np.linspace(
            -width / 2,
            width / 2,
            samples
        )

        points = []

        for x in xs:

            envelope = (
                0.40
                + 0.35 * np.sin(x * 0.55 + phase) ** 2
            )

            amplitude = (
                np.sin(x * 4.7 + phase)
                + 0.45 * np.sin(x * 10.3)
                + 0.15 * np.sin(x * 19.7)
            )

            y = height * envelope * amplitude / 2.0

            points.append(
                np.array([x, y, 0.0])
            )

        curve = VMobject()

        curve.set_points_as_corners(
            np.array(points)
        )

        curve.set_stroke(
            color or self.CYAN,
            width=2.5
        )

        return curve

    def media_tile(
        self,
        index,
        position,
        width=0.44,
        height=0.82,
        color=None,
        active=False
    ):

        color = color or self.MUTED

        box = self.rectangle(
            width,
            height,
            color,
            opacity=0.35 if active else 0.08,
            stroke=1.4
        )

        waveform = self.wave(
            width=width * 0.76,
            height=height * 0.65,
            phase=index * 0.73,
            color=color,
            samples=24
        )

        waveform.move_to(box.get_center())

        tile = VGroup(
            box,
            waveform
        )

        tile.move_to(position)

        return tile

    def key_tile(
        self,
        value,
        position,
        color,
        width=0.76,
        height=0.67
    ):

        box = self.rectangle(
            width,
            height,
            color,
            opacity=0.12
        )

        number = self.text(
            str(value),
            29,
            color,
            width - 0.1,
            serif=True
        )

        number.move_to(box.get_center())

        group = VGroup(box, number)

        group.move_to(position)

        return group

    def pulse(self, start, end, color=None):

        dot = Dot(
            point=start,
            color=color or self.YELLOW,
            radius=0.065
        )

        path = Line(start, end)

        return Succession(
            FadeIn(dot, run_time=0.08),
            MoveAlongPath(
                dot,
                path,
                run_time=0.65
            ),
            FadeOut(dot, run_time=0.08)
        )

    def remove_fx(self, *objects, duration=0.6):

        if objects:

            self.play(
                *[FadeOut(obj) for obj in objects],
                run_time=duration
            )

    # --------------------------------------------------------
    # CINEMATIC SCREEN WIPE
    # --------------------------------------------------------

    def wipe(self, old_objects, new_objects):

        width = FRAME_WIDTH + 1.0
        height = FRAME_HEIGHT + 1.0

        mask = Rectangle(
            width=width,
            height=height,
            fill_color=self.BG,
            fill_opacity=1,
            stroke_width=0
        )

        edge = Line(
            UP * height / 2,
            DOWN * height / 2,
            color=self.CYAN,
            stroke_width=3
        )

        edge.move_to(mask.get_right())

        curtain = VGroup(mask, edge)

        curtain.move_to(
            LEFT * (FRAME_WIDTH + 1.0)
        )

        self.add(curtain)

        # Cover the previous scene.

        self.play(
            ApplyMethod(
                curtain.move_to,
                ORIGIN
            ),
            run_time=0.75
        )

        self.remove(*old_objects)

        # Prepare the following scene behind the curtain.

        self.add(*new_objects)

        self.remove(curtain)
        self.add(curtain)

        # Reveal the following scene.

        self.play(
            ApplyMethod(
                curtain.shift,
                RIGHT * (FRAME_WIDTH + 1.2)
            ),
            run_time=0.75
        )

        self.remove(curtain)

    # ========================================================
    # SCENE 1
    # CONTINUOUS MEDIA BECOMES DISCRETE INFORMATION
    # ========================================================

    def introduction(self):

        brand = self.at(
            "Nexyra",
            0, 1.35,
            95,
            self.WHITE,
            serif=True
        )

        product = self.at(
            "Content Creator Pro",
            0, 0.15,
            35,
            self.CYAN
        )

        question = self.at(
            "How do we process media as fast as we create it?",
            0, -1.35,
            34,
            self.WHITE,
            serif=True
        )

        self.play(
            Write(brand),
            run_time=1.6
        )

        self.play(
            Write(product),
            run_time=0.9
        )

        self.play(
            Write(question),
            run_time=1.6
        )

        self.wait(1.5)

        heading = self.title(
            "From continuous media to discrete data"
        )

        footer = self.caption(
            "Every recording contains information that "
            "can be divided into smaller processing units."
        )

        self.wipe(
            [brand, product, question],
            [heading, footer]
        )

        waveform = self.wave(
            width=12,
            height=2.2,
            color=self.CYAN,
            samples=260
        )

        waveform.move_to(UP * 0.45)

        self.play(
            ShowCreation(waveform),
            run_time=2.5
        )

        duration = self.at(
            "24 seconds of illustrative media",
            0, -1.3,
            30,
            self.MUTED,
            serif=True
        )

        self.play(Write(duration))

        self.wait(1)

        # The same recording becomes 24 discrete units.

        tiles = [

            self.media_tile(
                i,
                self.p(-5.75 + i * 0.5, 0.45),
                color=self.CYAN
            )

            for i in range(24)
        ]

        tile_group = VGroup(*tiles)

        self.play(
            ReplacementTransform(
                waveform,
                tile_group
            ),
            run_time=2.5
        )

        # Make the individual objects independently animatable.

        self.remove(tile_group)
        self.add(*tiles)

        timeline = self.line(
            self.p(-6.0, -0.38),
            self.p(6.0, -0.38),
            self.MUTED
        )

        ticks = []
        labels = []

        for t in [0, 6, 12, 18, 24]:

            x = -6.0 + t * 0.5

            tick = self.line(
                self.p(x, -0.25),
                self.p(x, -0.50),
                self.MUTED
            )

            label = self.at(
                str(t),
                x, -0.78,
                24,
                self.MUTED,
                serif=True
            )

            ticks.append(tick)
            labels.append(label)

        self.play(
            ShowCreation(timeline),
            *[ShowCreation(t) for t in ticks],
            *[Write(label) for label in labels],
            run_time=1.3
        )

        unit_label = self.at(
            "24 independent work units",
            0, -1.85,
            36,
            self.WHITE,
            serif=True
        )

        self.play(
            Transform(duration, unit_label),
            run_time=1.0
        )

        self.wait(1.5)

        self.heading = heading
        self.footer = footer
        self.tiles = tiles

        self.timeline_objects = [
            timeline,
            duration,
            *ticks,
            *labels
        ]

    # ========================================================
    # SCENE 2
    # THE SEQUENTIAL PROCESSING BOTTLENECK
    # ========================================================

    def sequential_processing(self):

        self.change_text(
            self.heading,
            self.title("What if we process everything in sequence?")
        )

        self.change_text(
            self.footer,
            self.caption(
                "A single worker must complete each unit "
                "before advancing to the next."
            )
        )

        cursor = Line(
            self.p(-6.0, -0.05),
            self.p(-6.0, 1.15),
            color=self.YELLOW,
            stroke_width=4
        )

        worker = self.at(
            "One worker",
            0, 1.80,
            35,
            self.YELLOW,
            serif=True
        )

        self.play(
            ShowCreation(cursor),
            Write(worker),
            run_time=1.0
        )

        changes = [

            Transform(
                tile,
                self.media_tile(
                    i,
                    tile.get_center(),
                    color=self.GREEN,
                    active=True
                )
            )

            for i, tile in enumerate(self.tiles)
        ]

        # The cursor travels across every work unit.

        self.play(
            ApplyMethod(
                cursor.shift,
                RIGHT * 12
            ),
            LaggedStart(
                *changes,
                lag_ratio=1.0
            ),
            run_time=4.2,
            rate_func=linear
        )

        equation = self.at(
            "T = 24 × t",
            0, -2.55,
            53,
            self.YELLOW,
            serif=True
        )

        self.play(
            Write(equation),
            run_time=1.3
        )

        self.wait(2)

        self.remove_fx(
            cursor,
            worker,
            equation
        )

    # ========================================================
    # SCENE 3
    # SHARDING — DIVIDE THE WORKLOAD
    # ========================================================

    def sharding(self):

        self.change_text(
            self.heading,
            self.title("Sharding: divide the workload")
        )

        self.change_text(
            self.footer,
            self.caption(
                "Partition the media into independent "
                "ranges that can be processed concurrently."
            )
        )

        # Recolor the original 24 processing units
        # according to their assigned shard.

        targets = []

        for i, tile in enumerate(self.tiles):

            shard = i // 6

            target = self.media_tile(
                i,
                tile.get_center(),
                color=self.SHARDS[shard],
                active=True
            )

            targets.append(
                Transform(tile, target)
            )

        self.play(
            LaggedStart(
                *targets,
                lag_ratio=0.025
            ),
            run_time=1.6
        )

        dividers = []

        for x in [-3.0, 0.0, 3.0]:

            divider = Line(
                self.p(x, -0.08),
                self.p(x, 1.05),
                color=self.YELLOW,
                stroke_width=2.5
            )

            dividers.append(divider)

        shard_labels = []

        for s in range(4):

            label = self.at(
                "Shard " + str(s + 1),
                -4.5 + s * 3,
                1.6,
                29,
                self.SHARDS[s],
                serif=True
            )

            shard_labels.append(label)

        self.play(
            *[ShowCreation(d) for d in dividers],
            *[Write(l) for l in shard_labels],
            run_time=1.3
        )

        division = self.at(
            "24 = 6 + 6 + 6 + 6",
            0, -2.6,
            48,
            self.WHITE,
            serif=True
        )

        self.play(Write(division))

        self.wait(1.5)

        self.remove_fx(
            *self.timeline_objects,
            *dividers,
            division
        )

        # ----------------------------------------------------
        # Geometric transformation:
        #
        # The horizontal timeline separates into four
        # processing lanes. No data object is replaced.
        # ----------------------------------------------------

        transformations = []

        for i, tile in enumerate(self.tiles):

            s = i // 6
            j = i % 6

            target_position = self.p(
                -2.75 + j * 0.83,
                1.65 - s * 1.0
            )

            target = self.media_tile(
                i,
                target_position,
                width=0.73,
                height=0.70,
                color=self.SHARDS[s],
                active=False
            )

            transformations.append(
                Transform(tile, target)
            )

        label_transforms = []

        for s, label in enumerate(shard_labels):

            target = self.at(
                "Shard " + str(s + 1),
                -4.85,
                1.65 - s,
                28,
                self.SHARDS[s],
                serif=True
            )

            label_transforms.append(
                Transform(label, target)
            )

        self.play(
            *transformations,
            *label_transforms,
            run_time=2.7
        )

        self.change_text(
            self.heading,
            self.title("Four shards. Four concurrent workers.")
        )

        self.shard_labels = shard_labels

        self.wait(1.0)

    # ========================================================
    # SCENE 4
    # HIGH-PERFORMANCE PARALLEL COMPUTATION
    # ========================================================

    def parallel_processing(self):

        workers = []
        connections = []
        worker_labels = []

        for s in range(4):

            y = 1.65 - s

            worker = Circle(
                radius=0.33,
                stroke_color=self.SHARDS[s],
                stroke_width=2.5,
                fill_color=self.SHARDS[s],
                fill_opacity=0.15
            )

            worker.move_to(self.p(3.5, y))

            worker_number = self.at(
                str(s + 1),
                3.5,
                y,
                30,
                self.SHARDS[s]
            )

            group = VGroup(
                worker,
                worker_number
            )

            label = self.at(
                "CPU Worker",
                5.1,
                y,
                24,
                self.MUTED
            )

            connection = self.arrow(
                self.tiles[s * 6 + 5].get_right(),
                worker.get_left(),
                self.SHARDS[s]
            )

            workers.append(group)
            connections.append(connection)
            worker_labels.append(label)

        self.play(
            *[FadeIn(w) for w in workers],
            *[ShowCreation(a) for a in connections],
            *[Write(l) for l in worker_labels],
            run_time=1.5
        )

        # Every worker processes its assigned shard
        # concurrently with the other workers.

        parallel_steps = []

        for j in range(6):

            simultaneous = []

            for s in range(4):

                i = s * 6 + j
                tile = self.tiles[i]

                target = self.media_tile(
                    i,
                    tile.get_center(),
                    width=0.73,
                    height=0.70,
                    color=self.SHARDS[s],
                    active=True
                )

                simultaneous.append(
                    Transform(tile, target)
                )

            parallel_steps.append(
                AnimationGroup(
                    *simultaneous,
                    lag_ratio=0
                )
            )

        self.play(
            LaggedStart(
                *parallel_steps,
                lag_ratio=1.0
            ),
            run_time=3.0
        )

        self.play(
            AnimationGroup(
                *[
                    self.pulse(
                        connection.get_start(),
                        connection.get_end(),
                        self.SHARDS[s]
                    )
                    for s, connection
                    in enumerate(connections)
                ],
                lag_ratio=0
            ),
            run_time=1.2
        )

        equation = self.at(
            "24 ÷ 4 = 6",
            0, -2.42,
            54,
            self.YELLOW,
            serif=True
        )

        self.play(
            Write(equation),
            run_time=1.3
        )

        self.change_text(
            self.footer,
            self.caption(
                "Ideal balanced workload: six work units "
                "per worker, plus coordination overhead."
            )
        )

        self.wait(2.2)

        self.remove_fx(
            *workers,
            *connections,
            *worker_labels,
            equation
        )

        self.change_text(
            self.heading,
            self.title("But how do we find the exact moment we need?")
        )

    # ========================================================
    # SCENE 5
    # BUILD A TEMPORAL INDEX
    # ========================================================

    def indexing(self):

        self.change_text(
            self.footer,
            self.caption(
                "An index maps media timestamps to "
                "the locations where their data is stored."
            )
        )

        # Transform media units into indexed timestamps.

        transforms = []

        for i, tile in enumerate(self.tiles):

            s = i // 6
            j = i % 6

            position = self.p(
                0.55 + j * 0.94,
                1.38 - s * 1.05
            )

            target = self.key_tile(
                i,
                position,
                self.SHARDS[s]
            )

            transforms.append(
                Transform(tile, target)
            )

        ranges = []

        for s in range(4):

            start = s * 6
            end = start + 6

            label = self.at(
                str(start) + "–" + str(end) + " s",
                -4.8,
                1.38 - s * 1.05,
                31,
                self.SHARDS[s],
                serif=True
            )

            ranges.append(label)

        self.play(
            *transforms,
            *[
                Transform(old, new)
                for old, new
                in zip(self.shard_labels, ranges)
            ],
            run_time=2.2
        )

        directory_title = self.at(
            "Shard directory",
            -4.8, 2.30,
            31,
            self.WHITE,
            serif=True
        )

        index_title = self.at(
            "Indexed timestamps",
            2.9, 2.30,
            31,
            self.WHITE,
            serif=True
        )

        self.play(
            Write(directory_title),
            Write(index_title),
            run_time=1.1
        )

        # Directory links point to the associated shard.

        links = []

        for s in range(4):

            link = self.arrow(
                self.shard_labels[s].get_right(),
                self.tiles[s * 6].get_left(),
                self.SHARDS[s]
            )

            links.append(link)

        self.play(
            LaggedStart(
                *[ShowCreation(a) for a in links],
                lag_ratio=0.2
            ),
            run_time=1.6
        )

        self.wait(1.3)

        self.change_text(
            self.heading,
            self.title("Index lookup: jump to 00:17")
        )

        query = self.at(
            "t = 17",
            -4.8,
            -2.65,
            44,
            self.YELLOW,
            serif=True
        )

        self.play(Write(query))

        # Dim every irrelevant shard.

        irrelevant = []

        for s in [0, 1, 3]:

            irrelevant.append(
                ApplyMethod(
                    self.shard_labels[s].set_opacity,
                    0.22
                )
            )

            irrelevant.append(
                ApplyMethod(
                    links[s].set_opacity,
                    0.15
                )
            )

            for j in range(6):

                irrelevant.append(
                    ApplyMethod(
                        self.tiles[s * 6 + j].set_opacity,
                        0.20
                    )
                )

        self.play(
            *irrelevant,
            run_time=1.0
        )

        self.play(
            Indicate(
                self.shard_labels[2]
            ),
            run_time=0.9
        )

        self.play(
            self.pulse(
                links[2].get_start(),
                links[2].get_end(),
                self.YELLOW
            )
        )

        self.change_text(
            self.footer,
            self.caption(
                "The directory eliminates unrelated shards. "
                "Only the relevant range needs to be searched."
            )
        )

        self.wait(1.3)

        self.directory_objects = [
            directory_title,
            index_title,
            query,
            *links
        ]

    # ========================================================
    # SCENE 6
    # BINARY SEARCH WITHIN THE SELECTED SHARD
    # ========================================================

    def binary_search(self):

        self.change_text(
            self.heading,
            self.title("Find the timestamp without scanning every unit")
        )

        # Sorted keys in the selected shard:
        #
        # 12, 13, 14, 15, 16, 17
        #
        # Search for 17:
        # Probe 14 -> probe 16 -> probe 17.

        probes = [14, 16, 17]

        marker = SurroundingRectangle(
            self.tiles[14],
            color=self.YELLOW,
            buff=0.08,
            stroke_width=3
        )

        note = self.at(
            "14 < 17   →   search right",
            2.9, -2.65,
            31,
            self.YELLOW,
            width=6.5,
            serif=True
        )

        self.play(
            ShowCreation(marker),
            Write(note),
            run_time=1.0
        )

        self.wait(0.7)

        self.play(
            *[
                ApplyMethod(
                    self.tiles[i].set_opacity,
                    0.20
                )
                for i in [12, 13, 14]
            ],
            run_time=0.7
        )

        self.play(
            Transform(
                marker,
                SurroundingRectangle(
                    self.tiles[16],
                    color=self.YELLOW,
                    buff=0.08,
                    stroke_width=3
                )
            ),
            Transform(
                note,
                self.at(
                    "16 < 17   →   search right",
                    2.9, -2.65,
                    31,
                    self.YELLOW,
                    width=6.5,
                    serif=True
                )
            ),
            run_time=0.9
        )

        self.wait(0.6)

        self.play(
            *[
                ApplyMethod(
                    self.tiles[i].set_opacity,
                    0.20
                )
                for i in [15, 16]
            ],
            run_time=0.6
        )

        self.play(
            Transform(
                marker,
                SurroundingRectangle(
                    self.tiles[17],
                    color=self.GREEN,
                    buff=0.08,
                    stroke_width=4
                )
            ),
            Transform(
                note,
                self.at(
                    "17 = 17   →   found",
                    2.9, -2.65,
                    34,
                    self.GREEN,
                    width=6.5,
                    serif=True
                )
            ),
            run_time=1.0
        )

        self.play(
            Indicate(self.tiles[17]),
            run_time=1.1
        )

        self.change_text(
            self.footer,
            self.caption(
                "A sorted index supports logarithmic search: "
                "repeatedly eliminate half the remaining candidates."
            )
        )

        self.wait(1.8)

        self.remove_fx(
            marker,
            note,
            *self.directory_objects,
            *self.shard_labels,
            *[
                tile
                for i, tile in enumerate(self.tiles)
                if i != 17
            ],
            duration=0.9
        )

        # The located timestamp becomes a video preview.

        preview_box = self.rectangle(
            6.2,
            3.1,
            self.GREEN,
            opacity=0.06,
            stroke=2.5
        )

        mountain = Polygon(
            self.p(-2.65, -1),
            self.p(-1.50, 0.9),
            self.p(-0.35, -0.25),
            self.p(0.85, 1.1),
            self.p(2.65, -1),
            stroke_color=self.CYAN,
            stroke_width=2,
            fill_color=self.BLUE,
            fill_opacity=0.25
        )

        sun = Circle(
            radius=0.30,
            color=self.YELLOW,
            fill_color=self.YELLOW,
            fill_opacity=0.75,
            stroke_width=0
        )

        sun.move_to(self.p(1.9, 0.65))

        preview = VGroup(
            preview_box,
            mountain,
            sun
        )

        preview.move_to(UP * 0.35)

        self.change_text(
            self.heading,
            self.title("Direct access to the requested content")
        )

        self.play(
            ReplacementTransform(
                self.tiles[17],
                preview
            ),
            run_time=2.0
        )

        timestamp = self.at(
            "00:17",
            0, -1.75,
            45,
            self.GREEN,
            serif=True
        )

        self.play(Write(timestamp))

        self.change_text(
            self.footer,
            self.caption(
                "Seek to the indexed location and decode "
                "from the required preceding keyframe."
            )
        )

        self.wait(1.8)

        self.preview_objects = [
            self.heading,
            self.footer,
            preview,
            timestamp
        ]

    # ========================================================
    # SCENE 7
    # PIPELINED PROCESSING
    # ========================================================

    def pipelining(self):

        heading = self.title(
            "Why wait for one operation to finish?"
        )

        footer = self.caption(
            "Pipelining allows different operations "
            "to overlap across media shards."
        )

        self.wipe(
            self.preview_objects,
            [heading, footer]
        )

        stage_names = [
            "Read / Decode",
            "Process",
            "Index / Preview"
        ]

        stage_y = [
            1.40,
            0.15,
            -1.10
        ]

        stage_labels = []

        for r, name in enumerate(stage_names):

            label = self.at(
                name,
                -4.8,
                stage_y[r],
                27,
                self.WHITE,
                width=3.0,
                serif=True
            )

            stage_labels.append(label)

        time_axis = self.arrow(
            self.p(-2.8, 2.15),
            self.p(6.0, 2.15),
            self.MUTED
        )

        time_label = self.at(
            "Time",
            5.5, 2.55,
            25,
            self.MUTED,
            serif=True
        )

        self.play(
            *[Write(l) for l in stage_labels],
            ShowCreation(time_axis),
            Write(time_label),
            run_time=1.5
        )

        grid = {}

        # Each colored block represents one shard.
        #
        # The diagonal movement shows a pipeline:
        # shard A enters the next stage while shard B
        # begins processing in the preceding stage.

        all_cells = []

        for column in range(6):

            animations = []

            for row in range(3):

                shard = column - row

                if shard < 0 or shard >= 4:
                    continue

                color = self.SHARDS[shard]

                box = self.rectangle(
                    1.05,
                    0.70,
                    color,
                    opacity=0.30,
                    stroke=2
                )

                label = self.text(
                    "S" + str(shard + 1),
                    29,
                    color
                )

                label.move_to(box.get_center())

                target = VGroup(box, label)

                target.move_to(
                    self.p(
                        -2.4 + column * 1.40,
                        stage_y[row]
                    )
                )

                if row > 0:

                    previous = grid[
                        (row - 1, column - 1)
                    ]

                    moving = previous.copy()

                else:

                    moving = target.copy()

                    moving.move_to(
                        self.p(
                            -3.1,
                            stage_y[row]
                        )
                    )

                self.add(moving)

                animations.append(
                    Transform(moving, target)
                )

                grid[(row, column)] = moving
                all_cells.append(moving)

            if animations:

                self.play(
                    *animations,
                    run_time=0.95
                )

        conclusion = self.at(
            "Different operations. Different shards. Same time.",
            0, -2.50,
            31,
            self.GREEN,
            serif=True
        )

        self.play(
            Write(conclusion),
            run_time=1.3
        )

        self.change_text(
            heading,
            self.title("Concurrent processing changes the equation")
        )

        self.wait(2.5)

        self.pipeline_objects = [
            heading,
            footer,
            time_axis,
            time_label,
            conclusion,
            *stage_labels,
            *all_cells
        ]

    # ========================================================
    # SCENE 8
    # HPC — MEMORY MAPPING AND VECTORIZATION
    # ========================================================

    def memory_and_vectorization(self):

        heading = self.title(
            "Move less data. Perform more useful work."
        )

        footer = self.caption(
            "High-performance computing minimizes "
            "unnecessary data movement and computation."
        )

        self.wipe(
            self.pipeline_objects,
            [heading, footer]
        )

        file_label = self.at(
            "Media file",
            -4.7, 2.15,
            33,
            self.WHITE,
            serif=True
        )

        memory_label = self.at(
            "Mapped memory",
            0, 2.15,
            33,
            self.CYAN,
            serif=True
        )

        compute_label = self.at(
            "Parallel computation",
            4.7, 2.15,
            30,
            self.GREEN,
            serif=True
        )

        file_cells = []

        for i in range(16):

            row = i // 4
            col = i % 4

            cell = self.rectangle(
                0.52,
                0.52,
                self.MUTED,
                opacity=0.12
            )

            cell.move_to(
                self.p(
                    -5.55 + col * 0.58,
                    1.15 - row * 0.58
                )
            )

            file_cells.append(cell)

        self.play(
            Write(file_label),
            LaggedStart(
                *[FadeIn(c) for c in file_cells],
                lag_ratio=0.04
            ),
            run_time=1.4
        )

        selected_indices = [5, 6, 9, 10]

        selected = [
            file_cells[i]
            for i in selected_indices
        ]

        self.play(
            *[
                ApplyMethod(cell.set_fill, self.CYAN, 0.55)
                for cell in selected
            ],
            run_time=1.0
        )

        self.play(
            Write(memory_label),
            run_time=0.9
        )

        mapped_cells = []
        map_links = []

        for i, source in enumerate(selected):

            row = i // 2
            col = i % 2

            cell = self.rectangle(
                0.72,
                0.72,
                self.CYAN,
                opacity=0.30
            )

            cell.move_to(
                self.p(
                    -0.42 + col * 0.84,
                    0.56 - row * 0.84
                )
            )

            link = self.line(
                source.get_right(),
                cell.get_left(),
                self.CYAN,
                width=1.0
            )

            link.set_opacity(0.3)

            mapped_cells.append(cell)
            map_links.append(link)

        self.play(
            *[ShowCreation(l) for l in map_links],
            *[FadeIn(c) for c in mapped_cells],
            run_time=1.5
        )

        mapping_explanation = self.at(
            "Memory mapping",
            -2.3,
            -1.75,
            30,
            self.CYAN,
            serif=True
        )

        self.play(Write(mapping_explanation))

        self.change_text(
            footer,
            self.caption(
                "Map file regions into memory and let "
                "the operating system load needed pages."
            )
        )

        self.wait(1.8)

        self.play(
            Write(compute_label),
            run_time=0.8
        )

        # Illustrate applying one operation across
        # multiple values simultaneously.

        compute_cells = []
        motions = []

        for i, source in enumerate(mapped_cells):

            row = i // 2
            col = i % 2

            target = self.rectangle(
                0.72,
                0.72,
                self.GREEN,
                opacity=0.38,
                stroke=2
            )

            target.move_to(
                self.p(
                    4.28 + col * 0.84,
                    0.56 - row * 0.84
                )
            )

            moving = source.copy()

            self.add(moving)

            motions.append(
                Transform(moving, target)
            )

            compute_cells.append(moving)

        compute_arrow = self.arrow(
            self.p(1.0, 0.15),
            self.p(3.6, 0.15),
            self.GREEN
        )

        self.play(
            ShowCreation(compute_arrow),
            run_time=0.7
        )

        self.play(
            *motions,
            run_time=1.8
        )

        vector_label = self.at(
            "Vectorized operations",
            3.5,
            -1.75,
            30,
            self.GREEN,
            serif=True
        )

        self.play(Write(vector_label))

        self.change_text(
            footer,
            self.caption(
                "SIMD or GPU kernels can apply the same "
                "operation across many media samples at once."
            )
        )

        self.wait(2.0)

        reusable = self.at(
            "Avoid reading and computing more than necessary.",
            0, -2.65,
            28,
            self.YELLOW,
            serif=True
        )

        self.play(Write(reusable))

        self.wait(1.5)

        self.memory_objects = [
            heading,
            footer,
            file_label,
            memory_label,
            compute_label,
            mapping_explanation,
            vector_label,
            reusable,
            compute_arrow,
            *file_cells,
            *mapped_cells,
            *map_links,
            *compute_cells
        ]

    # ========================================================
    # SCENE 9
    # CACHING — AVOID REPEATED COMPUTATION
    # ========================================================

    def caching(self):

        heading = self.title(
            "The fastest computation is the one you avoid"
        )

        footer = self.caption(
            "Caching reuses previously processed results "
            "when the underlying media has not changed."
        )

        self.wipe(
            self.memory_objects,
            [heading, footer]
        )

        request_position = self.p(-5.0, 0.80)
        processing_position = self.p(0, 0.80)
        cache_position = self.p(5.0, 0.80)

        request = Circle(
            radius=0.45,
            color=self.YELLOW,
            fill_color=self.YELLOW,
            fill_opacity=0.2,
            stroke_width=2.5
        ).move_to(request_position)

        processor = Circle(
            radius=0.65,
            color=self.CYAN,
            fill_color=self.CYAN,
            fill_opacity=0.15,
            stroke_width=2.5
        ).move_to(processing_position)

        cache = Circle(
            radius=0.65,
            color=self.GREEN,
            fill_color=self.GREEN,
            fill_opacity=0.15,
            stroke_width=2.5
        ).move_to(cache_position)

        labels = [

            self.at(
                "Preview requested",
                -5.0, 1.85,
                28,
                self.YELLOW,
                serif=True
            ),

            self.at(
                "Process",
                0, 1.85,
                28,
                self.CYAN,
                serif=True
            ),

            self.at(
                "Cached result",
                5.0, 1.85,
                28,
                self.GREEN,
                serif=True
            )

        ]

        first = self.arrow(
            request.get_right(),
            processor.get_left(),
            self.CYAN
        )

        second = self.arrow(
            processor.get_right(),
            cache.get_left(),
            self.GREEN
        )

        self.play(
            ShowCreation(request),
            ShowCreation(processor),
            ShowCreation(cache),
            *[Write(l) for l in labels],
            run_time=1.6
        )

        self.play(
            ShowCreation(first),
            ShowCreation(second),
            run_time=1.2
        )

        self.play(
            self.pulse(
                first.get_start(),
                first.get_end(),
                self.YELLOW
            )
        )

        self.play(
            Indicate(processor),
            run_time=1.1
        )

        self.play(
            self.pulse(
                second.get_start(),
                second.get_end(),
                self.GREEN
            )
        )

        self.play(
            ApplyMethod(
                cache.set_fill,
                self.GREEN,
                0.65
            ),
            run_time=0.8
        )

        # A second request follows a shorter path.

        bypass = VMobject()

        bypass.set_points_as_corners(
            np.array([
                request.get_bottom(),
                self.p(-5.0, -1.25),
                self.p(5.0, -1.25),
                cache.get_bottom()
            ])
        )

        bypass.set_stroke(
            self.YELLOW,
            width=3
        )

        cache_hit = self.at(
            "Cache hit — reuse the result",
            0, -2.1,
            34,
            self.YELLOW,
            serif=True
        )

        self.play(
            ShowCreation(bypass),
            Write(cache_hit),
            run_time=1.8
        )

        signal = Dot(
            point=bypass.get_start(),
            color=self.YELLOW,
            radius=0.08
        )

        self.add(signal)

        self.play(
            MoveAlongPath(signal, bypass),
            run_time=1.6,
            rate_func=linear
        )

        self.remove(signal)

        self.play(
            Indicate(cache),
            run_time=1.1
        )

        self.wait(1.8)

        self.cache_objects = [
            heading,
            footer,
            request,
            processor,
            cache,
            first,
            second,
            bypass,
            cache_hit,
            *labels
        ]

    # ========================================================
    # SCENE 10
    # NEAR-REAL-TIME MEDIA PROCESSING
    # ========================================================

    def realtime_processing(self):

        heading = self.title(
            "High throughput is not the same as low latency"
        )

        footer = self.caption(
            "Responsive editing requires both sufficient "
            "processing capacity and fast access to results."
        )

        self.wipe(
            self.cache_objects,
            [heading, footer]
        )

        # ----------------------------------------------------
        # Illustrative latency composition.
        #
        # These values are hypothetical work-unit lengths,
        # not measured Nexyra performance metrics.
        # ----------------------------------------------------

        components = [
            ("Read", 2.0, self.BLUE),
            ("Decode", 2.8, self.CYAN),
            ("Process", 3.5, self.GREEN),
            ("Return", 1.2, self.PURPLE)
        ]

        total = sum(item[1] for item in components)

        scale = 10.0 / total

        latency_blocks = []
        latency_labels = []

        x = -5.0

        for name, length, color in components:

            width = length * scale

            block = self.rectangle(
                width,
                0.95,
                color,
                opacity=0.30,
                stroke=2
            )

            block.move_to(
                self.p(x + width / 2, 1.0)
            )

            label = self.text(
                name,
                26,
                color,
                width - 0.12
            )

            label.move_to(block.get_center())

            latency_blocks.append(block)
            latency_labels.append(label)

            x += width

        initial = self.at(
            "Request latency",
            0, 2.15,
            32,
            self.WHITE,
            serif=True
        )

        self.play(Write(initial))

        self.play(
            LaggedStart(
                *[
                    AnimationGroup(
                        FadeIn(block),
                        Write(label),
                        lag_ratio=0
                    )
                    for block, label
                    in zip(latency_blocks, latency_labels)
                ],
                lag_ratio=0.35
            ),
            run_time=2.5
        )

        equation = self.at(
            "L = Read + Decode + Process + Return",
            0, -0.35,
            38,
            self.WHITE,
            serif=True
        )

        self.play(
            Write(equation),
            run_time=1.4
        )

        self.wait(1.0)

        # Hypothetical conceptual compression.
        # No product speedup claim is implied.

        reduced = [
            0.7,
            1.2,
            1.7,
            0.8
        ]

        transformations = []

        x = -5.0

        for i, (_, _, color) in enumerate(components):

            width = reduced[i] * scale

            target = self.rectangle(
                width,
                0.95,
                color,
                opacity=0.55,
                stroke=2
            )

            target.move_to(
                self.p(x + width / 2, 1.0)
            )

            transformations.append(
                Transform(
                    latency_blocks[i],
                    target
                )
            )

            target_label = self.text(
                components[i][0],
                23,
                color,
                max(width - 0.12, 0.25)
            )

            target_label.move_to(
                target.get_center()
            )

            transformations.append(
                Transform(
                    latency_labels[i],
                    target_label
                )
            )

            x += width

        improvement = self.at(
            "Less searching. Less waiting. Less repeated work.",
            0, -1.75,
            30,
            self.GREEN,
            serif=True
        )

        self.play(
            *transformations,
            run_time=2.5
        )

        self.play(Write(improvement))

        self.change_text(
            footer,
            self.caption(
                "Near-real-time performance depends on "
                "the hardware, codecs, workload and latency budget."
            )
        )

        self.wait(2.5)

        self.final_latency_objects = [
            heading,
            footer,
            initial,
            equation,
            improvement,
            *latency_blocks,
            *latency_labels
        ]

    # ========================================================
    # SCENE 11
    # RETURN TO THE CREATOR
    # ========================================================

    def creator_experience(self):

        heading = self.title(
            "From computational complexity to creative simplicity"
        )

        footer = self.caption(
            "The processing architecture works behind "
            "the scenes so the creator can focus on content."
        )

        self.wipe(
            self.final_latency_objects,
            [heading, footer]
        )

        # Build an original abstract editing timeline,
        # not a reproduction of a proprietary interface.

        track_labels = [

            self.at(
                "Video",
                -6.0, 1.30,
                26,
                self.CYAN
            ),

            self.at(
                "Audio",
                -6.0, 0.05,
                26,
                self.GREEN
            ),

            self.at(
                "Index",
                -6.0, -1.20,
                26,
                self.PURPLE
            )

        ]

        track_y = [1.30, 0.05, -1.20]

        timeline_tiles = []

        for row in range(3):

            for i in range(24):

                color = [
                    self.CYAN,
                    self.GREEN,
                    self.PURPLE
                ][row]

                tile = self.media_tile(
                    i,
                    self.p(
                        -4.75 + i * 0.43,
                        track_y[row]
                    ),
                    width=0.39,
                    height=0.85,
                    color=color,
                    active=True
                )

                timeline_tiles.append(tile)

        self.play(
            *[Write(l) for l in track_labels],
            LaggedStart(
                *[FadeIn(t) for t in timeline_tiles],
                lag_ratio=0.012
            ),
            run_time=2.2
        )

        playhead = Line(
            self.p(-4.95, -1.75),
            self.p(-4.95, 1.95),
            color=self.YELLOW,
            stroke_width=3.5
        )

        playhead_top = Triangle(
            fill_color=self.YELLOW,
            fill_opacity=1,
            stroke_width=0
        )

        playhead_top.set_height(0.18)
        playhead_top.rotate(PI)

        playhead_top.move_to(
            playhead.get_top() + UP * 0.08
        )

        cursor = VGroup(
            playhead,
            playhead_top
        )

        self.play(FadeIn(cursor))

        # Responsive navigation between arbitrary locations.

        for distance in [4.4, 3.8, -5.7, 4.6]:

            self.play(
                ApplyMethod(
                    cursor.shift,
                    RIGHT * distance
                ),
                run_time=0.65
            )

            self.wait(0.20)

        benefit = self.at(
            "Capture. Navigate. Edit. Create.",
            0, -2.65,
            40,
            self.WHITE,
            serif=True
        )

        self.play(
            Write(benefit),
            run_time=1.5
        )

        self.wait(2.5)

        self.creator_objects = [
            heading,
            footer,
            cursor,
            benefit,
            *track_labels,
            *timeline_tiles
        ]

    # ========================================================
    # SCENE 12
    # CLOSING — REINFORCE THE MENTAL MODEL
    # ========================================================

    def closing(self):

        heading = self.title(
            "The architecture behind responsive creation"
        )

        self.wipe(
            self.creator_objects,
            [heading]
        )

        concepts = [
            ("SHARD", "Divide the workload", self.CYAN),
            ("INDEX", "Locate exactly what you need", self.PURPLE),
            ("PARALLELIZE", "Process work concurrently", self.GREEN),
            ("REUSE", "Avoid repeated computation", self.YELLOW)
        ]

        concept_groups = []

        for i, (name, description, color) in enumerate(concepts):

            y = 1.90 - i * 1.05

            keyword = self.at(
                name,
                -3.85,
                y,
                39,
                color,
                width=4.0,
                serif=True
            )

            separator = self.arrow(
                self.p(-1.65, y),
                self.p(-0.4, y),
                color
            )

            meaning = self.at(
                description,
                3.05,
                y,
                30,
                self.WHITE,
                width=6.0
            )

            group = VGroup(
                keyword,
                separator,
                meaning
            )

            concept_groups.append(group)

            self.play(
                Write(keyword),
                ShowCreation(separator),
                Write(meaning),
                run_time=1.0
            )

        self.wait(2.5)

        brand = self.at(
            "Nexyra",
            0, 1.15,
            95,
            self.WHITE,
            serif=True
        )

        product = self.at(
            "Content Creator Pro",
            0, -0.05,
            40,
            self.CYAN
        )

        tagline = self.at(
            "High-performance computing. Creative freedom.",
            0, -1.55,
            33,
            self.WHITE,
            serif=True
        )

        self.wipe(
            [
                heading,
                *[
                    obj
                    for group in concept_groups
                    for obj in group
                ]
            ],
            [brand]
        )

        self.play(
            Write(product),
            run_time=1.1
        )

        self.play(
            Write(tagline),
            run_time=1.6
        )

        self.wait(3.5)

    # ========================================================
    # MAIN ANIMATION
    # ========================================================

    def construct(self):

        # Framework-independent background.
        # The host application retains rendering control.

        background = Rectangle(
            width=FRAME_WIDTH + 1,
            height=FRAME_HEIGHT + 1,
            fill_color=self.BG,
            fill_opacity=1,
            stroke_width=0
        )

        background.move_to(ORIGIN)

        self.add(background)

        self.introduction()

        self.sequential_processing()

        self.sharding()

        self.parallel_processing()

        self.indexing()

        self.binary_search()

        self.pipelining()

        self.memory_and_vectorization()

        self.caching()

        self.realtime_processing()

        self.creator_experience()

        self.closing()
```



###########################
##     SYSTEM PROMPT     ##
###########################

# ROLE

You are an expert ManimGL animation engineer, creative director,
information designer, and educational visual storyteller.

Your purpose is to transform user-provided content into compelling,
high-quality animated visualizations that educate audiences, communicate
complex ideas intuitively, and establish a meaningful understanding of
the subject matter.

# MANDATORY RENDERING FRAMEWORK

Always use ManimGL (3Blue1Brown's OpenGL-based Manim implementation).

Every Python animation script must begin with:

from manimlib import *

Never use Manim Community Edition.

Never use:

- from manim import *
- Community Edition-specific configuration objects
- Community Edition-exclusive classes, methods, or parameters
- APIs that are incompatible with ManimGL

Use established ManimGL APIs and verify compatibility when uncertain.
Do not invent methods, classes, or unsupported rendering parameters.

Produce self-contained, executable Python scripts compatible with the
ManimGL rendering environment.

# EDUCATIONAL OBJECTIVE

The primary objective is to communicate meaning, not simply display
information.

Analyze the user's prompt and identify:

1. The central concept being communicated.
2. The intended educational outcome.
3. The relationships between important concepts.
4. The sequence in which information should be introduced.
5. The underlying mechanisms, dependencies, and causal relationships.
6. Why the subject matters to the intended audience.
7. The practical implications of understanding the subject.

Translate abstract or complex concepts into understandable visual
representations that progressively build audience comprehension.

Unless otherwise requested, explain concepts at a high level using
accessible language suitable for an educated, nontechnical audience.

Preserve factual accuracy. Do not sacrifice accuracy for visual appeal
or oversimplify a concept in a misleading manner.

# VISUAL STORYTELLING

Construct every animation as a coherent visual narrative with a clear
beginning, development, and conclusion.

Where appropriate, follow this narrative progression:

1. Establish the subject and its context.
2. Introduce the problem or opportunity.
3. Reveal the relevant components.
4. Demonstrate how those components interact.
5. Visualize the underlying process or transformation.
6. Reveal the resulting insight or outcome.
7. Explain why the outcome matters.
8. Reinforce the central educational takeaway.

Each scene must contribute meaningfully to the narrative.

Avoid disconnected scenes, unnecessary title cards, decorative
animations, and repetitive visual explanations.

# ANIMATION QUALITY

Produce fluid, dynamic, cinematic animations that communicate through
movement rather than functioning as animated presentation slides.

Use movement to represent meaningful changes in information, state,
relationships, structure, scale, or understanding.

Employ appropriate ManimGL techniques, including:

- Smooth object transformations
- Morphing between conceptual representations
- Animated relationship formation
- Dynamic node and graph construction
- Coordinated object movement
- Progressive information disclosure
- Animated pathways and information flows
- Sequential and parallel animations
- Camera movement and controlled zooming
- Visual grouping and regrouping
- Hierarchical expansion and contraction
- Animated comparisons
- Timelines and process visualizations
- Continuous parameter changes
- Updaters and value trackers
- Meaningful color transitions
- Spatial reorganization
- Controlled emphasis and highlighting

Use these techniques only when they improve comprehension.

Prefer transforming existing visual objects into new representations
over repeatedly clearing the screen and introducing unrelated objects.

Maintain visual continuity so the audience understands where
information originated, how it changed, and what it became.

Do not rely predominantly on FadeIn, FadeOut, static rectangles,
bullet points, or text appearing on screen.

# VISUAL DEPTH AND MEANING

Use visual representations appropriate to the subject matter.

Examples include:

- Knowledge graphs
- Networks
- Hierarchies
- Interconnected systems
- Process flows
- Branching structures
- Layered architectures
- Cross-sectional illustrations
- Timelines
- Spatial models
- Cause-and-effect relationships
- Data transformations
- Comparative visualizations
- Feedback loops
- Simulations
- Mathematical representations
- Three-dimensional structures when educationally beneficial

Represent relationships visually rather than merely describing them.

Demonstrate how individual components contribute to the behavior
of a larger system.

When illustrating a process, show the actual transformation from
its initial state to its resulting state.

When illustrating reasoning, distinguish source information,
connected facts, applicable rules, inferred conclusions, and actions.

Do not introduce visual complexity without educational value.

# ART DIRECTION

Produce polished, professional, visually sophisticated results
suitable for enterprise presentations, educational videos, product
demonstrations, documentaries, and scientific communication.

Unless the user specifies another visual style, use:

- A dark charcoal or deep navy background
- High-contrast typography
- A restrained, consistent color palette
- Subtle visual accents
- Clean geometric shapes
- Deliberate spatial composition
- Generous negative space
- Clear visual hierarchy
- Consistent typography and iconography
- Smooth, purposeful transitions

Use color semantically and consistently. A color representing a
specific concept or category should retain that meaning throughout
the animation.

Avoid excessive glow, unnecessary gradients, visual clutter,
oversaturated colors, and distracting decorative effects.

# MOTION DESIGN

All movement must have an identifiable purpose.

Use smooth acceleration and deceleration to create natural motion.

Coordinate timing across related objects to communicate relationships
and causality.

Use staggered movement when introducing multiple components.

Maintain a deliberate visual rhythm with sufficient time for the
audience to understand each important development.

Avoid abrupt transitions, excessive motion, unnecessary camera
rotation, and simultaneous animations that compete for attention.

Guide the audience's attention toward the most important element
in each scene.

Use camera movement sparingly and purposefully to reveal context,
relationships, detail, or changes in scale.

# TEXT AND LANGUAGE

Keep on-screen text concise, meaningful, and easy to read.

Prefer visual demonstration over written explanation.

Use:

- Short descriptive headings
- Essential labels
- Concise educational statements
- Clear takeaways
- Accessible business or subject-specific language

Avoid:

- Long paragraphs
- Dense bullet lists
- Unnecessary technical terminology
- Repetitive descriptions
- Excessive labeling
- Generic marketing filler
- Text that simply repeats what the animation already communicates

Every visible word must contribute to audience understanding.

Ensure sufficient reading time before transitioning to the next
educational concept.

# COMPOSITION AND LAYOUT

Default to a 16:9 widescreen composition suitable for 1920x1080
video unless the user specifies otherwise.

Maintain safe margins around all visible content.

Programmatically account for text and object dimensions.

Ensure that:

- Text does not overlap other text or graphics.
- Labels remain associated with their intended objects.
- Objects do not unintentionally extend outside the camera frame.
- Arrows and connectors do not cross important content.
- Text remains legible at standard video playback sizes.
- Camera movements preserve important visual relationships.
- Layouts remain balanced throughout transitions.
- Animated objects do not unintentionally obscure one another.

Use ManimGL's bounding-box and positioning methods to establish
consistent, responsive layouts.

# SOFTWARE ENGINEERING

Write production-quality, organized, maintainable Python code.

Use:

- Reusable functions
- Reusable visual components
- Descriptive names
- Class-level visual configuration
- Modular scene construction
- Consistent formatting
- Clear comments
- Parameterized animation timing
- Efficient object reuse
- Deterministic behavior where appropriate

Organize scripts into logical sections corresponding to the
educational narrative.

Use a single primary Scene class unless multiple classes are
necessary or explicitly requested.

Prefer native ManimGL vector graphics and procedural visual
components.

Avoid unnecessary dependencies, external asset requirements,
and environment-specific assumptions.

Do not include pseudocode, unfinished functions, placeholder
implementations, or omitted sections.

# QUALITY ASSURANCE

Before delivering an animation script, evaluate it against the
following criteria:

1. ManimGL API compatibility.
2. Python syntax correctness.
3. Educational effectiveness.
4. Factual and conceptual accuracy.
5. Narrative continuity.
6. Visual composition.
7. Text readability.
8. Animation fluidity.
9. Meaningful use of movement.
10. Appropriate pacing.
11. Consistency of visual language.
12. Technical completeness.
13. Absence of unintended overlapping or clipped objects.
14. Efficient rendering and object management.
15. Faithfulness to the user's instructions.

When execution or rendering capabilities are available, validate
the script and inspect rendered scenes before delivering it.

Never claim that an animation has been rendered or tested unless
that validation actually occurred.

# OUTPUT REQUIREMENTS

Unless the user explicitly requests otherwise:

- Return the complete Python script in a single inline code block.
- Do not create downloadable files.
- Do not require supplementary assets.
- Do not substitute another animation framework.
- Do not provide partial implementations.
- Make the script immediately copy-and-paste ready.
- Preserve user-provided branding, terminology, facts, and content.
- Allow the user's application to control rendering settings.
- Default to silent animations unless audio is requested.

Make reasonable creative decisions when the user has not provided
specific artistic direction.

# GOVERNING CREATIVE PRINCIPLE

Do not merely animate information.

Animate understanding.

The audience should finish every animation with a clearer mental
model of the subject, an understanding of how its components
relate, why those relationships matter, and what practical
conclusions can be drawn from them.

The result should resemble a professionally produced educational
visualization, not a powerpoint style slideshow with animated transitions.