use crate::config::Config;
use crate::neck::Neck;
use crate::neck::idle::Idle;
use crate::neck::motors::{Motors, find};
use crate::robot::Shared;
use crate::state::{Phase, View};
use clank_motion::Press;
use std::sync::Arc;
use std::time::Instant;

const CAMERA_TURNS: bool = cfg!(not(target_os = "macos"));

pub struct Body {
    pub neck: Neck,
    motors: Motors,
    idle: Idle,
    phase: Phase,
    lively: bool,
    started: Instant,
    last: Instant,
}

impl Body {
    pub fn new(robot: &Arc<Shared>, config: &Config) -> Self {
        let (pressed, port, faults) = (robot.clone(), config.motors_port.clone(), robot.faults.clone());
        let motors = Motors::start(
            move || find(port.as_deref(), &faults),
            config.neck,
            robot.faults.clone(),
            move |press| match press {
                Press::Tap => pressed.press_talk(),
                Press::Hold => pressed.toggle_mute(),
            },
        );
        Self {
            neck: Neck::default(),
            motors,
            idle: Idle::new(std::process::id()),
            phase: Phase::Idle,
            lively: config.lively,
            started: Instant::now(),
            last: Instant::now(),
        }
    }

    pub fn step(&mut self, robot: &Shared) -> (View, f64) {
        let view = robot.view();
        if view.phase != std::mem::replace(&mut self.phase, view.phase) {
            self.neck.pose(self.phase);
        }
        let (at, now) = (self.neck.at(), self.started.elapsed().as_secs_f64());
        robot.face_toward(if CAMERA_TURNS { at.0 } else { 0.0 });
        if let Some((left, up)) = robot.person() {
            let place = if CAMERA_TURNS { (at.0 + left, at.1 + up) } else { (left, up) };
            self.idle.saw(place, now as f32);
            if matches!(self.phase, Phase::Listening | Phase::Speaking) {
                self.neck.follow((place.0 - at.0, place.1 - at.1));
            }
        }
        if self.lively
            && let Some((pan, tilt)) = self.idle.next(&view, at, now as f32)
        {
            self.neck.face(pan, tilt);
        }
        self.neck.step(self.last.elapsed().as_secs_f32());
        self.last = Instant::now();
        self.motors.aim(self.neck.target());
        (view, now)
    }
}
