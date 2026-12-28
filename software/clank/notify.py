import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import httpx


def handler(on_card):
    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            size = int(self.headers.get("Content-Length") or 0)
            is_json = self.headers.get("Content-Type", "").startswith("application/json")
            if self.path != "/notify" or not is_json or size > 10_000:
                return self.answer(400)
            try:
                card = json.loads(self.rfile.read(size))
                title, text = str(card["title"])[:60], str(card.get("text", ""))[:280]
            except (ValueError, KeyError, TypeError):
                return self.answer(400)
            on_card(title, text, card.get("speak") is True)
            self.answer(204)

        def answer(self, code):
            self.send_response(code)
            self.end_headers()

        def log_message(self, *_):
            pass

    return Handler


def serve(port, on_card):
    server = ThreadingHTTPServer(("127.0.0.1", port), handler(on_card))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def send(port, title, text, aloud):
    try:
        card = {"title": title, "text": text, "speak": aloud}
        answer = httpx.post(f"http://127.0.0.1:{port}/notify", json=card, timeout=5)
    except httpx.HTTPError:
        return "Clank isn't running."
    return 0 if answer.status_code == 204 else "Clank didn't accept that card."
