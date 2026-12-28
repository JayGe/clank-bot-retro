import hmac
import secrets
import threading

import uvicorn
from mcp.server import MCPServer
from mcp.server.transport_security import TransportSecuritySettings

ABOUT = "Clank is a small desk robot. Its owner hears and sees what you send, so keep it short and plain."


def saved_key(path):
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch(mode=0o600)
        path.write_text(secrets.token_urlsafe(32))
    return path.read_text().strip()


class NeedsKey:
    def __init__(self, app, key):
        self.app, self.expected = app, f"Bearer {key}".encode()

    async def __call__(self, scope, receive, send):
        if scope["type"] == "http":
            given = dict(scope["headers"]).get(b"authorization", b"")
            if not hmac.compare_digest(given, self.expected):
                await send({"type": "http.response.start", "status": 401, "headers": []})
                await send({"type": "http.response.body", "body": b""})
                return
        await self.app(scope, receive, send)


def tools(robot):
    server = MCPServer("clank", instructions=ABOUT, log_level="WARNING")

    @server.tool()
    def answer_job(job: str, answer: str) -> str:
        """Give Clank the answer to a job it sent you. Clank shows it and says it aloud."""
        name = robot.bots.finish(job)
        if name is None:
            return "Clank is not waiting for that job, so nothing was shown."
        robot.notice(name.title(), answer[:600], True)
        return "Clank will say it."

    @server.tool()
    def show_card(title: str, text: str, aloud: bool = False) -> str:
        """Show a short notification on Clank's screen. Set aloud only if it matters right now."""
        robot.notice(title[:60], text[:280], aloud)
        return "Clank will show it."

    @server.tool()
    def status() -> dict:
        """Say what Clank is doing and which Bots it is waiting for."""
        return {"doing": robot.state.view()["phase"], "muted": robot.muted, "waiting_for": robot.bots.busy()}

    return server


def serve(robot, port, key):
    # The tunnel changes the host name, so the key is what protects this address.
    open_host = TransportSecuritySettings(enable_dns_rebinding_protection=False)
    app = tools(robot).streamable_http_app(stateless_http=True, json_response=True, transport_security=open_host)
    server = uvicorn.Server(uvicorn.Config(NeedsKey(app, key), host="127.0.0.1", port=port, log_level="warning"))
    threading.Thread(target=server.run, daemon=True).start()
    return server
