#![no_std]
#![no_main]

use clank_motion::{Board, Button, Lines, NAME, Order, USB_ID};
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::pwm::SetDutyCycle;
use panic_reset as _;
use rp2040_hal::fugit::MicrosDurationU32;
use rp2040_hal::gpio::Pins;
use rp2040_hal::{Clock, Sio, Timer, Watchdog, clocks, entry, pac, pwm, rom_data, usb};
use usb_device::bus::UsbBusAllocator;
use usb_device::device::{StringDescriptors, UsbDeviceBuilder, UsbVidPid};
use usbd_serial::{SerialPort, USB_CLASS_CDC};

const CRYSTAL_HZ: u32 = 12_000_000;
const COUNTS_PER_SECOND: u32 = 1_000_000;
const PULSE_EVERY: u16 = 20_000;
const TICK: MicrosDurationU32 = MicrosDurationU32::millis(5);
const STUCK: MicrosDurationU32 = MicrosDurationU32::millis(250);

#[unsafe(link_section = ".boot2")]
#[unsafe(no_mangle)]
#[used]
static BOOT2_FIRMWARE: [u8; 256] = rp2040_boot2::BOOT_LOADER_GENERIC_03H;

#[entry]
fn main() -> ! {
    let Some(mut chip) = pac::Peripherals::take() else { cortex_m::peripheral::SCB::sys_reset() };
    let mut watchdog = Watchdog::new(chip.WATCHDOG);
    let Ok(clocks) = clocks::init_clocks_and_plls(
        CRYSTAL_HZ,
        chip.XOSC,
        chip.CLOCKS,
        chip.PLL_SYS,
        chip.PLL_USB,
        &mut chip.RESETS,
        &mut watchdog,
    ) else {
        cortex_m::peripheral::SCB::sys_reset()
    };
    let timer = Timer::new(chip.TIMER, &mut chip.RESETS, &clocks);
    let sio = Sio::new(chip.SIO);
    let pins = Pins::new(chip.IO_BANK0, chip.PADS_BANK0, sio.gpio_bank0, &mut chip.RESETS);

    let slices = pwm::Slices::new(chip.PWM, &mut chip.RESETS);
    let (mut pan_slice, mut tilt_slice) = (slices.pwm3, slices.pwm4);
    let divide = (clocks.system_clock.freq().to_Hz() / COUNTS_PER_SECOND) as u8;
    pan_slice.set_div_int(divide);
    tilt_slice.set_div_int(divide);
    pan_slice.set_top(PULSE_EVERY - 1);
    tilt_slice.set_top(PULSE_EVERY - 1);
    pan_slice.enable();
    tilt_slice.enable();
    let (mut pan, mut tilt) = (pan_slice.channel_b, tilt_slice.channel_a);
    let _ = (pan.set_duty_cycle(0), tilt.set_duty_cycle(0));
    let (_d9, _d10) = (pan.output_to(pins.gpio7), tilt.output_to(pins.gpio8));
    let mut d11 = pins.gpio9.into_pull_up_input();
    let mut light = pins.gpio11.into_push_pull_output();

    let bus = usb::UsbBus::new(chip.USBCTRL_REGS, chip.USBCTRL_DPRAM, clocks.usb_clock, true, &mut chip.RESETS);
    let bus = UsbBusAllocator::new(bus);
    let mut serial = SerialPort::new(&bus);
    let words = StringDescriptors::default().manufacturer("Clank").product("Clank motors").serial_number(NAME);
    let device = UsbDeviceBuilder::new(&bus, UsbVidPid(USB_ID.0, USB_ID.1)).strings(&[words]);
    let Ok(device) = device.and_then(|device| device.max_packet_size_0(64)) else {
        cortex_m::peripheral::SCB::sys_reset()
    };
    let mut device = device.device_class(USB_CLASS_CDC).build();

    let (mut board, mut button, mut lines) = (Board::default(), Button::default(), Lines::default());
    let mut next = timer.get_counter() + TICK;
    watchdog.start(STUCK);
    loop {
        if device.poll(&mut [&mut serial]) {
            let mut heard = [0; 64];
            if let Ok(count) = serial.read(&mut heard) {
                lines.feed(&heard[..count], |line| match Order::read(line) {
                    Some(Order::Update) => rom_data::reset_to_usb_boot(0, 0),
                    Some(order) => board.obey(order),
                    None => {}
                });
            }
        }
        if timer.get_counter() < next {
            continue;
        }
        next += TICK;
        watchdog.feed();
        let seconds = TICK.to_micros() as f32 / 1e6;
        let pulses = board.step(seconds);
        let (pan_pulse, tilt_pulse) = pulses.unwrap_or_default();
        let _ = (pan.set_duty_cycle(pan_pulse), tilt.set_duty_cycle(tilt_pulse));
        let _ = light.set_state(pulses.is_some().into());
        if let Some(press) = button.step(d11.is_low().unwrap_or(false), seconds) {
            let _ = serial.write(press.word().as_bytes());
            let _ = serial.write(b"\n");
        }
    }
}
