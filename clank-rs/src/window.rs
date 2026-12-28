use crate::face::{Canvas, DESK, Face, SCREEN, draw_desk};
use crate::neck::Neck;
use crate::robot::Shared;
use crate::state::Phase;
use anyhow::Result;
use minifb::{Key, KeyRepeat, MouseButton, ScaleMode, Window, WindowOptions};
use std::time::Instant;

fn press(key: Key, robot: &Shared, neck: &mut Neck) {
    match key {
        Key::Space => robot.press_talk(),
        Key::M => robot.toggle_mute(),
        Key::C => robot.change(|view| (view.card, view.photo, view.caption) = (None, None, String::new())),
        Key::Left => neck.nudge(-15.0, 0.0),
        Key::Right => neck.nudge(15.0, 0.0),
        Key::Up => neck.nudge(0.0, 6.0),
        Key::Down => neck.nudge(0.0, -6.0),
        _ => {}
    }
}

pub fn show(robot: &Shared, whole_robot: bool) -> Result<()> {
    let (size, scale) = if whole_robot { (DESK, 2.0) } else { (SCREEN, 1.0) };
    let options = WindowOptions {
        borderless: !whole_robot,
        title: whole_robot,
        scale_mode: ScaleMode::AspectRatioStretch,
        ..WindowOptions::default()
    };
    let mut window = Window::new("Clank", size.0 as usize, size.1 as usize, options)?;
    window.set_target_fps(30);
    let (mut screen, mut desk) = (Canvas::new(SCREEN, scale)?, Canvas::new(size, scale)?);
    let (mut face, mut neck, mut phase) = (Face::default(), Neck::default(), Phase::Idle);
    let (started, mut last, mut held) = (Instant::now(), Instant::now(), false);
    let mut pixels = Vec::new();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for key in window.get_keys_pressed(KeyRepeat::No) {
            press(key, robot, &mut neck);
        }
        let down = window.get_mouse_down(MouseButton::Left);
        if down && !std::mem::replace(&mut held, down) {
            robot.press_talk();
        }
        held = down;
        let view = robot.view();
        if view.phase != std::mem::replace(&mut phase, view.phase) {
            neck.pose(phase);
        }
        neck.step(last.elapsed().as_secs_f32());
        last = Instant::now();
        face.draw(&mut screen, &view, started.elapsed().as_secs_f32());
        let shown = if whole_robot {
            draw_desk(&mut desk, &screen, &neck);
            &desk
        } else {
            &screen
        };
        pixels.clear();
        pixels.extend(shown.pixels());
        window.update_with_buffer(&pixels, shown.size().0, shown.size().1)?;
    }
    robot.quiet();
    Ok(())
}
