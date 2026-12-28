use crate::character::Character;
use crate::config::Config;
use crate::face::desk::{DESK, draw_desk};
use crate::face::{Canvas, Face, SCREEN};
use crate::neck::Neck;
use crate::neck::idle::Idle;
use crate::neck::motors::{Motors, find};
use crate::robot::Shared;
use crate::state::Phase;
use anyhow::Result;
use clank_motion::Press;
use minifb::{Key, KeyRepeat, MouseButton, ScaleMode, Window, WindowOptions};
use std::sync::Arc;
use std::time::Instant;

const CAMERA_TURNS: bool = cfg!(not(target_os = "macos"));

fn press(key: Key, robot: &Shared, neck: &mut Neck) {
    match key {
        Key::Space => robot.press_talk(),
        Key::M => robot.toggle_mute(),
        Key::C => robot.clear(),
        Key::Left => neck.nudge(-15.0, 0.0),
        Key::Right => neck.nudge(15.0, 0.0),
        Key::Up => neck.nudge(0.0, 6.0),
        Key::Down => neck.nudge(0.0, -6.0),
        _ => {}
    }
}

pub fn show(
    robot: &Arc<Shared>,
    config: &Config,
    character: &Character,
    whole_robot: bool,
    awake: impl Fn() -> bool,
) -> Result<()> {
    let (size, scale) = if whole_robot { (DESK, 2.0) } else { (SCREEN, 1.0) };
    let options = WindowOptions {
        borderless: !whole_robot,
        title: whole_robot,
        scale_mode: ScaleMode::AspectRatioStretch,
        ..WindowOptions::default()
    };
    let mut window = Window::new(&character.name, size.0 as usize, size.1 as usize, options)?;
    window.set_target_fps(30);
    window.set_cursor_visibility(whole_robot);
    let (pressed, port) = (robot.clone(), config.motors_port.clone());
    let motors = Motors::start(
        move || find(port.as_deref()),
        config.neck,
        move |press| match press {
            Press::Tap => pressed.press_talk(),
            Press::Hold => pressed.toggle_mute(),
        },
    );
    let (mut screen, mut desk) = (Canvas::new(SCREEN, scale)?, Canvas::new(size, scale)?);
    let (mut face, mut neck, mut phase) = (Face::new(character.color), Neck::default(), Phase::Idle);
    let (started, mut last, mut held) = (Instant::now(), Instant::now(), false);
    let mut idle = Idle::new(std::process::id());
    let mut pixels = Vec::new();
    while awake() && window.is_open() && !window.is_key_down(Key::Escape) {
        for key in window.get_keys_pressed(KeyRepeat::No) {
            press(key, robot, &mut neck);
        }
        let down = window.get_mouse_down(MouseButton::Left);
        if down && !std::mem::replace(&mut held, down) {
            robot.touch();
        }
        held = down;
        let view = robot.view();
        if view.phase != std::mem::replace(&mut phase, view.phase) {
            neck.pose(phase);
        }
        let (at, now) = (neck.at(), started.elapsed().as_secs_f32());
        robot.face_toward(if CAMERA_TURNS { at.0 } else { 0.0 });
        if let Some((left, up)) = robot.person() {
            let place = if CAMERA_TURNS { (at.0 + left, at.1 + up) } else { (left, up) };
            idle.saw(place, now);
            if matches!(phase, Phase::Listening | Phase::Speaking) {
                neck.follow((place.0 - at.0, place.1 - at.1));
            }
        }
        if config.lively
            && let Some((pan, tilt)) = idle.next(&view, at, now)
        {
            neck.face(pan, tilt);
        }
        neck.step(last.elapsed().as_secs_f32());
        last = Instant::now();
        motors.aim(neck.target());
        face.draw(&mut screen, &view, now);
        let shown = if whole_robot {
            draw_desk(&mut desk, &screen, &neck);
            &desk
        } else {
            &screen
        };
        pixels.clear();
        pixels.extend(shown.pixels());
        if config.screen_flipped && !whole_robot {
            pixels.reverse();
        }
        window.update_with_buffer(&pixels, shown.size().0, shown.size().1)?;
    }
    Ok(())
}
