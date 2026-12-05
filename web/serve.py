#!/usr/bin/env python3
import http.server
import os
import socketserver

PORT = int(os.environ.get("PORT", "8002"))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


class SlimeHandler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".html": "text/html; charset=utf-8",
        ".css": "text/css; charset=utf-8",
        ".js": "application/javascript; charset=utf-8",
        ".mjs": "application/javascript; charset=utf-8",
        ".jpg": "image/jpeg",
        ".jpeg": "image/jpeg",
        ".png": "image/png",
        ".wav": "audio/wav",
        ".mp3": "audio/mpeg",
        ".ogg": "audio/ogg",
    }

    def translate_path(self, path):
        clean = path.split("?", 1)[0].split("#", 1)[0]
        if clean in ("/", "/index.html"):
            return os.path.join(ROOT, "web", "index.html")
        if clean == "/slime_surge.wasm":
            return os.path.join(ROOT, "ci-out", "web", "slime_surge.wasm")
        if clean.startswith("/assets/"):
            return os.path.join(ROOT, clean.lstrip("/"))
        return os.path.join(ROOT, "web", clean.lstrip("/"))

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        self.send_header("Access-Control-Allow-Origin", "*")
        super().end_headers()


class ThreadingHTTPServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    allow_reuse_address = True
    daemon_threads = True


if __name__ == "__main__":
    with ThreadingHTTPServer(("0.0.0.0", PORT), SlimeHandler) as httpd:
        print(f"Slime-Surge preview listening on http://0.0.0.0:{PORT}", flush=True)
        httpd.serve_forever()
