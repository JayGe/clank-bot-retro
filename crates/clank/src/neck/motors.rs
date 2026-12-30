use crate::Plain;
use crate::faults::{Faults, Step};
use anyhow::Result;
use clank_motion::{Fit, Lines, NAME, Order, Press, USB_ID};
use serialport::SerialPortType;
use std::io::{ErrorKind, Read, Write};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant};

const LOOK_AGAIN: Duration = Duration::from_secs(2);
const STEADY: Duration = Duration::from_secs(60);
const ANSWER_WAIT: Duration = Duration::from_millis(10);
const SHOW_EACH: Duration = Duration::from_secs(2);
const SEND_EVERY: Duration = Duration::from_millis(50);
const NOT_FOUND: &str = "I can't find my motor board. Check its USB cable, and that Clank's program is on it.";

pub trait Wire: Read + Write + Send {}
impl<T: Read + Write + Send> Wire for T {}

fn open(port: &str, faults: &Faults) -> Option<Box<dyn Wire>> {
    let open = serialport::new(port, 115_200).timeout(ANSWER_WAIT).open();
    faults.blame(Step::Motors, open.map_err(Into::into)).ok().map(|port| Box::new(port) as Box<dyn Wire>)
}

pub fn find(chosen: Option<&str>, faults: &Faults) -> Option<Box<dyn Wire>> {
    if let Some(port) = chosen {
        return open(port, faults);
    }
    let ours = |port: &serialport::SerialPortInfo| match &port.port_type {
        SerialPortType::UsbPort(usb) => {
            (usb.vid, usb.pid) == USB_ID
                && usb.serial_number.as_deref() == Some(NAME)
                && !port.port_name.contains("/tty.")
        }
        _ => false,
    };
    open(&serialport::available_ports().ok()?.into_iter().find(ours)?.port_name, faults)
}

struct Link {
    wire: Box<dyn Wire>,
    lines: Lines,
}

impl Link {
    fn new(wire: Box<dyn Wire>) -> Self {
        Self { wire, lines: Lines::default() }
    }

    fn exchange(&mut self, order: Order, mut pressed: impl FnMut(Press)) -> Result<()> {
        self.wire.write_all(order.to_string().as_bytes())?;
        let mut heard = [0; 64];
        match self.wire.read(&mut heard) {
            Ok(0) => anyhow::bail!("the motor board was unplugged"),
            Ok(count) => {
                self.lines.feed(&heard[..count], |line| Press::read(line).into_iter().for_each(&mut pressed));
                Ok(())
            }
            Err(problem) if matches!(problem.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => Ok(()),
            Err(problem) => Err(problem.into()),
        }
    }
}

pub struct Motors {
    orders: SyncSender<(f32, f32)>,
}

impl Motors {
    pub fn start(
        find: impl FnMut() -> Option<Box<dyn Wire>> + Send + 'static,
        fit: Fit,
        faults: Faults,
        pressed: impl FnMut(Press) + Send + 'static,
    ) -> Self {
        let (orders, waiting) = sync_channel(4);
        std::thread::spawn(move || drive(&waiting, find, fit, &faults, pressed));
        Self { orders }
    }

    pub fn aim(&self, place: (f32, f32)) {
        let _ = self.orders.try_send(place);
    }
}

fn drive(
    orders: &Receiver<(f32, f32)>,
    mut find: impl FnMut() -> Option<Box<dyn Wire>>,
    fit: Fit,
    faults: &Faults,
    mut pressed: impl FnMut(Press),
) {
    let (mut link, mut looked): (Option<Link>, Option<Instant>) = (None, None);
    while let Ok(first) = orders.recv() {
        let (pan, tilt) = orders.try_iter().last().unwrap_or(first);
        if link.is_none() && looked.is_none_or(|at| at.elapsed() >= LOOK_AGAIN) {
            looked = Some(Instant::now());
            link = find().map(Link::new);
        }
        let Some(open) = &mut link else { continue };
        if let Err(problem) = open.exchange(Order::Aim { pan, tilt, fit }, &mut pressed) {
            faults.failed(Step::Motors, &problem);
            link = None;
        } else if looked.is_some_and(|at| at.elapsed() >= STEADY) {
            faults.worked(Step::Motors);
        }
    }
}

pub fn exercise(chosen: Option<&str>, fit: Fit) -> Result<()> {
    let mut link = Link::new(find(chosen, &Faults::default()).ok_or_else(|| Plain::error(NOT_FOUND))?);
    let tour = [
        ("middle", 0.0, 0.0),
        ("to Clank's own left", 25.0, 0.0),
        ("to Clank's own right", -25.0, 0.0),
        ("up", 0.0, 10.0),
        ("down", 0.0, -6.0),
        ("middle", 0.0, 0.0),
    ];
    let (_never, pause) = sync_channel::<()>(0);
    for (name, pan, tilt) in tour {
        println!("{name}");
        let began = Instant::now();
        while began.elapsed() < SHOW_EACH {
            link.exchange(Order::Aim { pan, tilt, fit }, |press| println!("button: {}", press.word()))?;
            let _ = pause.recv_timeout(SEND_EVERY);
        }
    }
    println!("Wrong way round? Set CLANK_PAN_BACKWARDS=on or CLANK_TILT_BACKWARDS=on in .env.");
    println!("Not quite straight? Set CLANK_PAN_ZERO or CLANK_TILT_ZERO to a few degrees, such as -3.");
    Ok(())
}

pub fn prepare_update(chosen: Option<&str>) -> Result<()> {
    let mut link = Link::new(find(chosen, &Faults::default()).ok_or_else(|| Plain::error(NOT_FOUND))?);
    link.wire.write_all(Order::Update.to_string().as_bytes())?;
    link.wire.flush()?;
    println!("The motor board now shows up as a drive called RPI-RP2. Copy clank-motors.uf2 onto it.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock;
    use clank_motion::Board;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::channel;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Pretend {
        board: Board,
        lines: Lines,
        says: Vec<u8>,
        pulses: Vec<(u16, u16)>,
        broken: bool,
    }

    #[derive(Clone, Default)]
    struct Cable(Arc<Mutex<Pretend>>);

    impl Read for Cable {
        fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
            let mut end = lock(&self.0);
            let count = end.says.len().min(into.len());
            into[..count].copy_from_slice(&end.says.drain(..count).collect::<Vec<_>>());
            if count == 0 { Err(ErrorKind::TimedOut.into()) } else { Ok(count) }
        }
    }

    impl Write for Cable {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            let mut end = lock(&self.0);
            if std::mem::take(&mut end.broken) {
                return Err(ErrorKind::BrokenPipe.into());
            }
            let Pretend { board, lines, pulses, .. } = &mut *end;
            lines.feed(bytes, |line| board.obey(Order::read(line).unwrap()));
            pulses.extend(board.step(0.03));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn aim_until(motors: &Motors, place: (f32, f32), done: impl Fn() -> bool) {
        let began = Instant::now();
        while !done() {
            assert!(began.elapsed() < Duration::from_secs(10), "the motors never got there");
            motors.aim(place);
            std::thread::yield_now();
        }
    }

    #[test]
    fn the_head_reaches_its_place_and_presses_come_back_after_a_replug() {
        let cable = Cable::default();
        let (to_find, (press, pressed)) = (cable.clone(), channel());
        let found = Arc::new(AtomicUsize::new(0));
        let count = found.clone();
        let faults = Faults::default();
        let fit = Fit { pan_zero: 2.0, ..Fit::default() };
        let motors = Motors::start(
            move || {
                count.fetch_add(1, Ordering::Relaxed);
                Some(Box::new(to_find.clone()))
            },
            fit,
            faults.clone(),
            move |what| {
                press.send(what).unwrap();
            },
        );
        let arrived = |place| {
            let cable = cable.clone();
            move || lock(&cable.0).pulses.last() == Some(&fit.pulses(place))
        };
        aim_until(&motors, (30.0, 10.0), arrived((30.0, 10.0)));
        lock(&cable.0).says = b"tap\nho".to_vec();
        aim_until(&motors, (30.0, 10.0), || lock(&cable.0).says.is_empty());
        lock(&cable.0).says = b"ld\n".to_vec();
        assert_eq!(pressed.recv_timeout(Duration::from_secs(5)), Ok(Press::Tap));
        aim_until(&motors, (30.0, 10.0), || lock(&cable.0).says.is_empty());
        assert_eq!(pressed.recv_timeout(Duration::from_secs(5)), Ok(Press::Hold));
        lock(&cable.0).broken = true;
        aim_until(&motors, (0.0, 0.0), || !lock(&cable.0).broken);
        assert_eq!(found.load(Ordering::Relaxed), 1);
        aim_until(&motors, (0.0, 0.0), arrived((0.0, 0.0)));
        assert_eq!(found.load(Ordering::Relaxed), 2, "it never looked for the board again");
        assert_eq!(faults.next(), Some(Step::Motors));
    }
}
