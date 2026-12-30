"""
The pretend living room: a XIAO with the same button addresses and password
check as the real one, wired to an HDMI switch, and a page that shows the lot.
"""
import hashlib
import json
import re
import secrets
import socket
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote

HERE = Path(__file__).parent
PASSWORD = "demo"
CODES = {"Input 1": 0x1B, "Input 2": 0x1E, "Input 3": 0x0D, "Input 4": 0x12,
         "Input 5": 0x10, "Auto-switching on or off": 0x0E,
         "ARC on or off": 0x0F, "Power on": 0x5C, "Power off": 0x1F}

lock = threading.RLock()
S = dict(power=True, input=1, auto=False, arc=False, pc=True, uhd=True,
         xiao=True, desktop=True, x=50, y=50, title="", text="",
         said="Tap an input on your phone", bad=False)


def say(text, bad=False):
    S.update(said=text, bad=bad)


def ir(button):
    """What the switch does when it sees this button's IR code."""
    with lock:
        if button == "Power on":
            S["power"] = True
        elif not S["power"]:
            pass                                  # assumed: asleep, ignores the rest
        elif button == "Power off":
            S["power"] = False
        elif button.startswith("Input"):
            S["input"] = int(button[-1])
        elif button.startswith("Auto"):
            S["auto"] = not S["auto"]
        elif button.startswith("ARC"):
            S["arc"] = not S["arc"]
        say(f"XIAO sent {button} (IR 0x01 0x{CODES[button]:02X})")


def touch(what):
    """Someone presses a button in the room, not on the phone."""
    with lock:
        if what == "panel":
            if S["power"]:
                S["input"] = S["input"] % 5 + 1
            say("Button on the switch pressed: the phone isn't told")
        elif what in ("pc", "uhd"):
            S[what] = not S[what]
            mine, other = {"pc": (1, 2), "uhd": (2, 1)}[what]
            other_on = S["uhd" if what == "pc" else "pc"]
            say(f"{'Mini PC' if what == 'pc' else 'UHD player'} turned {'on' if S[what] else 'off'}")
            if S["auto"] and S["power"]:
                if S[what]:
                    S["input"] = mine
                elif S["input"] == mine and other_on:
                    S["input"] = other
        elif what == "xiao":
            S["xiao"] = not S["xiao"]
            say("XIAO is back" if S["xiao"] else "XIAO unplugged: try an input now", not S["xiao"])


md5 = lambda s: hashlib.md5(s.encode()).hexdigest()
NONCE = secrets.token_hex(8)


class Room(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def reply(self, code, body=b"", kind="text/plain", **headers):
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        for k, v in headers.items():
            self.send_header(k.replace("_", "-"), v)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        files = {"/": ("room.html", "text/html; charset=utf-8"),
                 "/room.js": ("room.js", "text/javascript"),
                 "/room.css": ("room.css", "text/css")}
        if self.path == "/events":                # a XIAO lists its buttons here
            if not S["xiao"]:
                return self.hang_up()
            if not self.authorised("GET"):
                return self.ask_for_login()
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            for name in CODES:
                entity = {"id": f"button/{name}", "domain": "button", "name": name}
                self.wfile.write(f"event: state\r\ndata: {json.dumps(entity)}\r\n\r\n".encode())
            self.close_connection = True
        elif self.path == "/state":
            with lock:
                self.reply(200, json.dumps(S).encode(), "application/json")
        elif self.path in files:
            name, kind = files[self.path]
            self.reply(200, (HERE / name).read_bytes(), kind)
        else:
            self.reply(404)

    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length") or 0))
        if m := re.fullmatch(r"/touch/(panel|pc|uhd|xiao)", self.path):
            touch(m[1])
            return self.reply(200)
        if not S["xiao"]:                         # unplugged: just hang up
            return self.hang_up()
        if not self.authorised("POST"):
            return self.ask_for_login()
        m = re.fullmatch(r"/button/([^/]+)/press", self.path)
        button = m and unquote(m[1])
        if button not in CODES:
            return self.reply(404)
        ir(button)
        self.reply(200)

    def hang_up(self):
        self.close_connection = True
        self.connection.shutdown(socket.SHUT_RDWR)

    def ask_for_login(self):
        self.reply(401, WWW_Authenticate=f'Digest realm="esphome", qop="auth", nonce="{NONCE}"')

    def authorised(self, method):
        d = {k: v.strip('"') for k, v in re.findall(
            r'(\w+)=("[^"]*"|[^,\s]+)', self.headers.get("Authorization", ""))}
        try:
            want = md5(":".join([md5(f"admin:esphome:{PASSWORD}"), d["nonce"], d["nc"],
                                 d["cnonce"], d["qop"], md5(f"{method}:{d['uri']}")]))
            return d["nonce"] == NONCE and d["uri"] == self.path and d["response"] == want
        except KeyError:
            return False


if __name__ == "__main__":
    ThreadingHTTPServer(("0.0.0.0", 8766), Room).serve_forever()
