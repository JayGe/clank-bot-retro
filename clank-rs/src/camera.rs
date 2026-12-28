use crate::Plain;
use anyhow::Result;
use image::RgbImage;
use image::codecs::jpeg::JpegEncoder;

const LONGEST_SIDE: u32 = 1024;

pub trait Camera: Send {
    fn photo(&mut self) -> Result<RgbImage>;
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

pub struct Lens;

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
        Ok(sized(frame.decode_image::<RgbFormat>()?))
    }
}

#[cfg(not(target_os = "macos"))]
impl Camera for Lens {
    fn photo(&mut self) -> Result<RgbImage> {
        let arguments = ["-n", "-t", "800", "--rotation", "180", "--width", "1024", "--height", "768", "-o", "-"];
        let taken = std::process::Command::new("rpicam-still").args(arguments).output()?;
        if !taken.status.success() {
            return Err(Plain::error("I can't use the camera. Check its ribbon cable."));
        }
        Ok(sized(image::load_from_memory(&taken.stdout)?.into_rgb8()))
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
}
