import os
import sys
import threading
import time

os.environ["OPENCV_AVFOUNDATION_SKIP_AUTH"] = "1"

import cv2  # noqa: E402

NOT_ALLOWED = "I'm not allowed to use the camera. Turn it on in System Settings, Privacy and Security, Camera."


def allowed():
    if sys.platform != "darwin":
        return True
    import AVFoundation as av

    if av.AVCaptureDevice.authorizationStatusForMediaType_(av.AVMediaTypeVideo) == av.AVAuthorizationStatusAuthorized:
        return True
    answered, answer = threading.Event(), []
    av.AVCaptureDevice.requestAccessForMediaType_completionHandler_(
        av.AVMediaTypeVideo, lambda yes: (answer.append(yes), answered.set())
    )
    answered.wait(60)
    return bool(answer and answer[0])


class Webcam:
    def photo(self):
        if not allowed():
            raise RuntimeError(NOT_ALLOWED)
        device = cv2.VideoCapture(0, cv2.CAP_AVFOUNDATION if sys.platform == "darwin" else cv2.CAP_ANY)
        try:
            frame = None
            deadline = time.monotonic() + 1.5
            while time.monotonic() < deadline:
                ok, latest = device.read()
                frame = latest if ok else frame
            if frame is None:
                raise RuntimeError("The camera opened but gave me no picture. Is another app using it?")
            return to_jpeg(frame)
        finally:
            device.release()


def to_jpeg(frame, longest=1024):
    scale = min(1, longest / max(frame.shape[:2]))
    small = cv2.resize(frame, None, fx=scale, fy=scale)
    return cv2.imencode(".jpg", small, [cv2.IMWRITE_JPEG_QUALITY, 85])[1].tobytes()
