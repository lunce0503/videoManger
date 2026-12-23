"""Send webcam video. Run with an optional host:port argument."""
import getpass
import http.client
import sys
import time
import cv2

host = sys.argv[1] if len(sys.argv)>1 else '127.0.0.1:7811'
key = getpass.getpass('Device key: ').strip()
conn = http.client.HTTPConnection(host, timeout=4)
camera = cv2.VideoCapture(0)
try:
    while True:
        ok, frame = camera.read()
        if not ok:
            raise SystemExit('Cannot read camera')
        height, width = frame.shape[:2]
        scale = min(1, 1280/max(width,height))
        if scale < 1:
            frame = cv2.resize(frame, None, fx=scale, fy=scale)
        ok, jpeg = cv2.imencode('.jpg', frame, [cv2.IMWRITE_JPEG_QUALITY,80])
        if not ok:
            continue
        try:
            conn.request('PUT','/frame',jpeg.tobytes(),{
                'Authorization':'Bearer '+key,'Content-Type':'image/jpeg'})
            response = conn.getresponse()
            response.read()
            if response.status != 204:
                print('HTTP',response.status)
                time.sleep(1)
        except (OSError,http.client.HTTPException):
            conn.close()
            time.sleep(1)
        time.sleep(0.066)
finally:
    camera.release()
    conn.close()
