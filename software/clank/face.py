import io
import math
import random

import pygame

SCREEN = (800, 480)
BLACK, WHITE = (16, 17, 20), (240, 236, 226)
CORAL, GREY, RED, GREEN = (226, 112, 72), (120, 122, 128), (230, 70, 60), (90, 200, 130)
BODY, BODY_DARK, TRACK = (190, 92, 54), (150, 70, 40), (44, 46, 51)

LIDS = {"sleepy": 0.55, "curious": 0.0, "sad": 0.25, "happy": 0.12, "smug": 0.38, "offended": 0.3}
STATUS = {
    "idle": "Press Space to talk",
    "listening": "Listening",
    "thinking": "Thinking",
    "looking": "Looking",
    "speaking": "Space to interrupt",
}


class Face:
    def __init__(self):
        self.next_blink, self.blink_from = 2.0, -1.0
        self.gaze = [0.0, 0.0]
        self.fonts = {}

    def font(self, size):
        if size not in self.fonts:
            self.fonts[size] = pygame.font.SysFont("avenirnext,helveticaneue,dejavusans,arial", size)
        return self.fonts[size]

    def blink(self, now):
        if now > self.next_blink:
            self.blink_from, self.next_blink = now, now + random.uniform(2.2, 6.0)
        progress = (now - self.blink_from) / 0.18
        return math.sin(progress * math.pi) if 0 <= progress <= 1 else 0.0

    def look_towards(self, view, now):
        wander = (math.sin(now * 0.7) * 10, math.sin(now * 0.45) * 6)
        goal = {"thinking": (26, -26), "looking": (0, 8), "listening": (0, -4)}.get(view["phase"], wander)
        self.gaze = [g + (t - g) * 0.15 for g, t in zip(self.gaze, goal)]

    def draw(self, screen, view, now, muted=False):
        screen.fill(BLACK)
        self.look_towards(view, now)
        if view["photo"]:
            self.draw_photo(screen, view["photo"])
            self.draw_eyes(screen, view, now, (645, 150), 0.5)
        elif view["card"]:
            self.draw_card(screen, *view["card"])
            self.draw_eyes(screen, view, now, (645, 150), 0.5)
        else:
            self.draw_eyes(screen, view, now, (400, 185), 1.0)
        self.draw_words(screen, view, muted)

    def draw_eyes(self, screen, view, now, centre, scale):
        x, y = centre
        width, height = 150 * scale, 185 * scale
        if view["mood"] == "surprised":
            height *= 1.12
        shut = max(self.blink(now), LIDS.get(view["mood"], 0.0))
        for side in (-1, 1):
            self.draw_eye(screen, view["mood"], x + side * 88 * scale, y, width, height, shut, side, scale)
        self.draw_mouth(screen, view, x, y + 135 * scale, scale)

    def draw_eye(self, screen, mood, x, y, width, height, shut, side, scale):
        if mood == "curious" and side > 0:
            height *= 0.86
        open_height = max(8 * scale, height * (1 - shut))
        top = y - height / 2 + (height - open_height) * 0.6
        eye = pygame.Rect(x - width / 2, top, width, open_height)
        pygame.draw.rect(screen, WHITE, eye, border_radius=int(min(width, open_height) * 0.42))
        if open_height > height * 0.3:
            spot = (x + self.gaze[0] * scale - side * 8 * scale, eye.centery + self.gaze[1] * scale)
            radius = (30 if mood == "love" else 24) * scale
            pygame.draw.circle(screen, CORAL if mood == "love" else BLACK, spot, radius)
            pygame.draw.circle(screen, WHITE, (spot[0] + 8 * scale, spot[1] - 9 * scale), 7 * scale)
        self.draw_brow(screen, mood, eye, side, scale)

    def draw_brow(self, screen, mood, eye, side, scale):
        if mood == "offended":
            inner, outer = (eye.left, eye.right) if side > 0 else (eye.right, eye.left)
            top, drop = eye.top - 4 * scale, 58 * scale
            pygame.draw.polygon(screen, BLACK, [(outer, top), (inner, top), (inner, top + drop)])

    def draw_mouth(self, screen, view, x, y, scale):
        if view["phase"] == "speaking":
            tall = (10 + 46 * view["loudness"]) * scale
            pygame.draw.ellipse(screen, WHITE, (x - 30 * scale, y - tall / 2, 60 * scale, tall))
            return
        box = pygame.Rect(x - 34 * scale, y - 26 * scale, 68 * scale, 44 * scale)
        if view["mood"] == "sad":
            pygame.draw.arc(screen, WHITE, box.move(0, 22 * scale), 0.3, math.pi - 0.3, max(2, int(7 * scale)))
        elif view["mood"] in ("smug", "offended"):
            lift = 12 * scale if view["mood"] == "smug" else -5 * scale
            pygame.draw.line(screen, WHITE, (x - 28 * scale, y), (x + 28 * scale, y - lift), max(2, int(8 * scale)))
        elif view["mood"] == "surprised":
            pygame.draw.circle(screen, WHITE, (x, y), 15 * scale, max(2, int(6 * scale)))
        else:
            pygame.draw.arc(screen, WHITE, box, math.pi + 0.3, -0.3, max(2, int(7 * scale)))

    def draw_photo(self, screen, photo):
        picture = pygame.image.load(io.BytesIO(photo))
        scale = min(440 / picture.get_width(), 300 / picture.get_height())
        picture = pygame.transform.smoothscale_by(picture, scale)
        screen.blit(picture, picture.get_rect(center=(260, 180)))

    def draw_card(self, screen, title, text):
        pygame.draw.rect(screen, (38, 40, 46), (36, 36, 450, 290), border_radius=24)
        pygame.draw.rect(screen, CORAL, (36, 60, 7, 242), border_radius=4)
        self.lines(screen, title, 30, WHITE, (66, 58), 400, 2)
        self.lines(screen, text, 23, (200, 200, 205), (66, 142), 400, 6)

    def draw_words(self, screen, view, muted):
        if view["caption"]:
            self.lines(screen, view["caption"], 24, (215, 213, 207), (40, 352), 720, 3)
        words = "Microphone off" if muted else STATUS.get(view["phase"], "")
        if view.get("waiting"):
            words += f"  ·  Waiting for {', '.join(name.title() for name in view['waiting'])}"
        live = {"listening": GREEN, "looking": RED}.get(view["phase"], GREY)
        colour = RED if muted else live
        pygame.draw.circle(screen, colour, (46, 455), 7 + 5 * view["loudness"] * (view["phase"] == "listening"))
        screen.blit(self.font(19).render(words, True, colour), (64, 443))

    def lines(self, screen, text, size, colour, at, width, most):
        rows, row = [], ""
        for word in text.split():
            longer = f"{row} {word}".strip()
            if self.font(size).size(longer)[0] > width and row:
                rows.append(row)
                row = word
            else:
                row = longer
        rows.append(row)
        if len(rows) > most:
            rows = [*rows[: most - 1], rows[most - 1] + " …"]
        for index, line in enumerate(rows):
            screen.blit(self.font(size).render(line, True, colour), (at[0], at[1] + index * int(size * 1.35)))


class Desk:
    """Draws the whole robot around the face, so the Mac shows how the head would move."""

    size = (1000, 860)

    def draw(self, window, face, view):
        window.fill((232, 229, 222))
        turn, tilt = view["pan"], view["tilt"]
        for x in (130, 730):
            pygame.draw.polygon(window, TRACK, [(x, 800), (x, 655), (x + 140, 655), (x + 140, 800)])
        pygame.draw.rect(window, BODY, (225, 600, 550, 200), border_radius=16)
        pygame.draw.rect(window, BODY_DARK, (225, 600, 550, 14), border_radius=7)
        for y in (668, 688, 708, 728):
            pygame.draw.rect(window, BODY_DARK, (400, y, 200, 8), border_radius=4)
        pygame.draw.rect(window, TRACK, (440, 540, 120, 70))
        width = math.cos(math.radians(turn))
        head = pygame.Surface((900, 580), pygame.SRCALPHA)
        pygame.draw.rect(head, BODY, head.get_rect(), border_radius=40)
        pygame.draw.rect(head, BLACK, (24, 24, 852, 532), border_radius=26)
        head.blit(face, (50, 50))
        head = pygame.transform.smoothscale(head, (int(740 * width), 477))
        window.blit(head, head.get_rect(center=(500 + turn * 2.2, 305 - tilt * 2.2)))
