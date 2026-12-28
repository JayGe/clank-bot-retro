PAN, UP, DOWN = 60.0, 20.0, 10.0
SPEED = 120.0

POSES = {
    "idle": (0, 0),
    "listening": (0, 6),
    "thinking": (18, 10),
    "looking": (0, -4),
    "speaking": (0, 2),
}


class Neck:
    """Moves smoothly towards a target and never past the limits. A servo version overrides move()."""

    def __init__(self):
        self.pan = self.tilt = 0.0
        self.target = (0.0, 0.0)

    def aim(self, pan, tilt):
        self.target = (max(-PAN, min(PAN, pan)), max(-DOWN, min(UP, tilt)))

    def step(self, seconds):
        reach = SPEED * seconds
        pan, tilt = self.target
        self.pan += max(-reach, min(reach, pan - self.pan))
        self.tilt += max(-reach, min(reach, tilt - self.tilt))
        self.move(self.pan, self.tilt)

    def move(self, pan, tilt):
        pass
