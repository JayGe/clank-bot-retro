use crate::Plain;
use crate::faults::Step;
use crate::sight::camera::{Camera, Frames, Lens, sized};
use anyhow::Result;
use image::{RgbImage, imageops};
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use std::sync::mpsc::{Receiver, channel, sync_channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const BETWEEN_PICTURES: Duration = Duration::from_millis(100);

fn open() -> Result<nokhwa::Camera> {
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
    Ok(camera)
}

fn picture(camera: &mut nokhwa::Camera, flipped: bool) -> Result<RgbImage> {
    let photo = sized(camera.frame()?.decode_image::<RgbFormat>()?);
    Ok(if flipped { imageops::rotate180(&photo) } else { photo })
}

struct Webcam {
    pictures: Option<Receiver<Result<RgbImage>>>,
    filming: Option<JoinHandle<()>>,
}

impl Iterator for Webcam {
    type Item = RgbImage;

    fn next(&mut self) -> Option<RgbImage> {
        self.pictures.as_ref()?.recv().ok()?.ok()
    }
}

impl Drop for Webcam {
    fn drop(&mut self) {
        self.pictures = None;
        if self.filming.take().is_some_and(|filming| filming.join().is_err()) {
            eprintln!("{}: the camera stopped unexpectedly", Step::Watching);
        }
    }
}

impl Camera for Lens {
    fn photo(&mut self) -> Result<RgbImage> {
        let mut camera = open()?;
        let settled = Instant::now() + Duration::from_millis(1200);
        while Instant::now() < settled {
            camera.frame()?;
        }
        let photo = picture(&mut camera, self.flipped);
        camera.stop_stream()?;
        photo
    }

    fn watch(&mut self) -> Result<Frames> {
        let ((sender, pictures), flipped) = (sync_channel(0), self.flipped);
        let filming = std::thread::spawn(move || {
            let mut camera = match open() {
                Ok(camera) => camera,
                Err(problem) => {
                    let _ = sender.send(Err(problem));
                    return;
                }
            };
            let mut sent = None::<Instant>;
            loop {
                if sent.is_some_and(|sent| sent.elapsed() < BETWEEN_PICTURES) && camera.frame().is_ok() {
                    continue;
                }
                let shot = picture(&mut camera, flipped);
                if sender.send(shot).is_err() {
                    break;
                }
                sent = Some(Instant::now());
            }
            if let Err(problem) = camera.stop_stream() {
                eprintln!("{}: the camera did not stop: {problem:#}", Step::Watching);
            }
        });
        let mut webcam = Webcam { pictures: Some(pictures), filming: Some(filming) };
        let first = webcam.pictures.as_ref().and_then(|pictures| pictures.recv().ok());
        let first = first.ok_or_else(|| Plain::error("I can't use the camera."))??;
        Ok(Box::new(std::iter::once(first).chain(std::iter::from_fn(move || webcam.next()))))
    }
}
