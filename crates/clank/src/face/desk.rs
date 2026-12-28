use crate::face::canvas::{BLACK, CORAL, Canvas, Rgb, WHITE};
use crate::neck::Neck;
use tiny_skia::PathBuilder;

pub const DESK: (f32, f32) = (760.0, 860.0);
const SHELL: Rgb = [52, 53, 57];
const SHELL_DARK: Rgb = [34, 35, 38];
const WALL: Rgb = [208, 207, 203];

fn base(desk: &mut Canvas, color: Rgb) {
    let mut shape = PathBuilder::new();
    shape.move_to(150.0, 790.0);
    shape.cubic_to(162.0, 690.0, 186.0, 575.0, 252.0, 565.0);
    shape.line_to(508.0, 565.0);
    shape.cubic_to(574.0, 575.0, 598.0, 690.0, 610.0, 790.0);
    shape.close();
    desk.draw(shape, color, None);
}

pub fn draw_desk(desk: &mut Canvas, face: &Canvas, neck: &Neck) {
    desk.clear(WALL);
    for x in [180.0, 286.0, 434.0, 540.0] {
        desk.rounded(x, 806.0, 40.0, 14.0, 3.0, BLACK);
    }
    desk.rounded(162.0, 786.0, 436.0, 24.0, 8.0, SHELL_DARK);
    base(desk, SHELL);
    desk.rounded(148.0, 784.0, 464.0, 9.0, 4.0, WHITE);
    desk.circle(380.0, 690.0, 29.0, SHELL_DARK, None);
    desk.circle(380.0, 690.0, 17.0, CORAL, None);
    desk.rounded(356.0, 440.0, 48.0, 128.0, 0.0, BLACK);
    let (pan, tilt) = neck.at();
    let narrow = pan.to_radians().cos();
    let (x, top) = (380.0 + pan * 0.25, 58.0 - tilt * 2.0);
    let ears = 199.0 * narrow;
    for side in [-1.0, 1.0] {
        let hidden = side * pan.to_radians().sin() * 20.0;
        desk.rounded(x + side * ears - 26.0 + hidden, top + 190.0, 52.0, 138.0, 16.0, SHELL_DARK);
    }
    desk.rounded(x - 180.0 * narrow, top, 360.0 * narrow, 456.0, 96.0, WHITE);
    desk.rounded(x - 173.0 * narrow, top + 7.0, 346.0 * narrow, 442.0, 90.0, SHELL);
    let eye = x + pan * 0.3;
    desk.circle(eye, top + 72.0, 39.0, WHITE, None);
    desk.circle(eye, top + 72.0, 33.0, SHELL_DARK, None);
    desk.circle(eye, top + 72.0, 20.0, BLACK, None);
    desk.rounded(x - 141.0 * narrow, top + 128.0, 282.0 * narrow, 282.0, 12.0, BLACK);
    let fit = 266.0 / face.map.width() as f32;
    desk.image(&face.map, x - 133.0 * narrow, top + 136.0, fit * narrow, fit);
}
