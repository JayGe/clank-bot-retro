use crate::Plain;
use anyhow::Result;
use image::codecs::jpeg::JpegEncoder;
use image::{GrayImage, RgbImage};
use std::io::Read;

const LONGEST_SIDE: u32 = 1024;

pub type Frames = Box<dyn Iterator<Item = GrayImage> + Send>;

pub trait Camera: Send {
    fn photo(&mut self) -> Result<RgbImage>;
    fn watch(&mut self) -> Result<Frames>;
}

pub fn to_jpeg(photo: &RgbImage) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 85).encode_image(photo)?;
    Ok(bytes)
}

fn sized(photo: RgbImage) -> RgbImage {
    if photo.width().max(photo.height()) <= LONGEST_SIDE {
        return photo;
    }
    image::DynamicImage::from(photo)
        .resize(LONGEST_SIDE, LONGEST_SIDE, image::imageops::FilterType::Triangle)
        .into_rgb8()
}

pub struct Lens {
    pub flipped: bool,
}

#[cfg(target_os = "macos")]
impl Camera for Lens {
    fn photo(&mut self) -> Result<RgbImage> {
        use nokhwa::pixel_format::RgbFormat;
        use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
        use std::sync::mpsc::channel;
        use std::time::{Duration, Instant};

        let (answer, answered) = channel();
        nokhwa::nokhwa_initialize(move |allowed| {
            let _ = answer.send(allowed);
        });
        if !answered.recv_timeout(Duration::from_secs(60)).unwrap_or(false) {
            return Err(Plain::error(
                "I'm not allowed to use the camera. Turn it on in System Settings, Privacy and Security, Camera.",
            ));
        }
        let format = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
        let mut camera = nokhwa::Camera::new(CameraIndex::Index(0), format)?;
        camera.open_stream()?;
        let settled = Instant::now() + Duration::from_millis(1200);
        let mut frame = camera.frame()?;
        while Instant::now() < settled {
            frame = camera.frame()?;
        }
        camera.stop_stream()?;
        let photo = sized(frame.decode_image::<RgbFormat>()?);
        Ok(if self.flipped { image::imageops::rotate180(&photo) } else { photo })
    }

    fn watch(&mut self) -> Result<Frames> {
        Err(Plain::error("Following a face works on the robot only."))
    }
}

#[cfg(not(target_os = "macos"))]
const CAMERA_TROUBLE: &str = "I can't use the camera. Check its ribbon cable.";

#[cfg(not(target_os = "macos"))]
fn turned(flipped: bool) -> [&'static str; 2] {
    ["--rotation", if flipped { "180" } else { "0" }]
}

#[cfg(not(target_os = "macos"))]
impl Camera for Lens {
    fn photo(&mut self) -> Result<RgbImage> {
        let arguments = ["-n", "-t", "800", "--width", "1024", "--height", "768", "-o", "-"];
        let mut command = std::process::Command::new("rpicam-still");
        let taken = command.args(arguments).args(turned(self.flipped)).output();
        let taken = taken.map_err(|_| Plain::error(CAMERA_TROUBLE))?;
        if !taken.status.success() {
            return Err(Plain::error(CAMERA_TROUBLE));
        }
        Ok(sized(image::load_from_memory(&taken.stdout)?.into_rgb8()))
    }

    fn watch(&mut self) -> Result<Frames> {
        let size = ["--width", "640", "--height", "360", "--mode", "2304:1296"];
        let arguments = ["-n", "-t", "0", "--framerate", "5", "--codec", "yuv420", "--flush", "-o", "-"];
        let mut command = std::process::Command::new("rpicam-vid");
        command.args(size).args(arguments).args(turned(self.flipped));
        Ok(Box::new(Stream::open(command, (640, 360))?))
    }
}

pub struct Stream {
    camera: std::process::Child,
    pictures: std::process::ChildStdout,
    size: (u32, u32),
}

impl Stream {
    pub fn open(mut command: std::process::Command, size: (u32, u32)) -> Result<Self> {
        use std::process::Stdio;
        let mut camera = command.stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::null()).spawn()?;
        let pictures = camera.stdout.take().ok_or_else(|| anyhow::anyhow!("the camera sends nothing"))?;
        Ok(Self { camera, pictures, size })
    }
}

impl Iterator for Stream {
    type Item = GrayImage;

    fn next(&mut self) -> Option<GrayImage> {
        let light = (self.size.0 * self.size.1) as usize;
        let mut frame = vec![0; light + light / 2];
        self.pictures.read_exact(&mut frame).ok()?;
        frame.truncate(light);
        GrayImage::from_raw(self.size.0, self.size.1, frame)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if self.camera.kill().and_then(|()| self.camera.wait()).is_err() {
            eprintln!("the camera did not stop");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photos_are_made_small_enough_to_send() {
        let photo = sized(RgbImage::new(4000, 3000));
        assert_eq!(photo.dimensions(), (1024, 768));
        assert!(to_jpeg(&photo).unwrap().starts_with(&[0xff, 0xd8]));
        assert_eq!(sized(RgbImage::new(640, 480)).dimensions(), (640, 480));
    }

    #[test]
    fn a_stream_gives_whole_pictures_and_ends_when_the_camera_does() {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "printf 'aaaaaaaaccccbbbbbbbbccccaaa'"]);
        let frames: Vec<_> = Stream::open(command, (4, 2)).unwrap().map(GrayImage::into_raw).collect();
        assert_eq!(frames, [vec![b'a'; 8], vec![b'b'; 8]]);
    }

    #[test]
    fn closing_a_stream_stops_the_camera() {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "echo $$; exec sleep 60"]);
        let mut stream = Stream::open(command, (2, 1)).unwrap();
        let id = stream.camera.id();
        assert!(stream.next().is_some());
        drop(stream);
        let alive = std::process::Command::new("kill").args(["-0", &id.to_string()]).output().unwrap();
        assert!(!alive.status.success());
    }
}
