"""Launcher for the Snake 3D page.

    python main.py                      serve the page locally and open it in the browser
    python main.py --screenshot f.png   draw ~120+ frames in a hidden browser and save a PNG
    python main.py --self-test f.json   play a scripted game in a hidden browser, save results

The game itself is plain HTML/CSS/JS (index.html); this file only helps run it.
"""
import argparse
import functools
import html
import http.server
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import webbrowser

HERE = os.path.dirname(os.path.abspath(__file__))


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".css": "text/css",
        ".html": "text/html",
    }

    def log_message(self, *args):
        pass


def start_server():
    handler = functools.partial(QuietHandler, directory=HERE)
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, "http://127.0.0.1:%d/" % srv.server_address[1]


def find_browser():
    names = ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "chrome", "msedge", "microsoft-edge"]
    for n in names:
        p = shutil.which(n)
        if p:
            return p
    candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    ]
    for c in candidates:
        if os.path.exists(c):
            return c
    return None


def headless(browser, url, extra, budget_ms):
    profile = tempfile.mkdtemp(prefix="snake3d-")
    args = [
        browser,
        "--headless=new",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-gpu-sandbox",
        "--use-gl=angle",
        "--use-angle=swiftshader",
        "--enable-unsafe-swiftshader",
        "--hide-scrollbars",
        "--window-size=1280,800",
        "--user-data-dir=" + profile,
        "--virtual-time-budget=%d" % budget_ms,
    ]
    if hasattr(os, "geteuid") and os.geteuid() == 0:
        args.append("--no-sandbox")
    args += extra + [url]
    try:
        return subprocess.run(args, capture_output=True, timeout=120)
    finally:
        shutil.rmtree(profile, ignore_errors=True)


def do_screenshot(path):
    browser = find_browser()
    if not browser:
        sys.exit("No Chrome/Chromium/Edge found for --screenshot")
    srv, url = start_server()
    try:
        out = os.path.abspath(path)
        os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
        # 3 s of page time at 60 fps is about 180 frames
        headless(browser, url, ["--screenshot=" + out], 3000)
    finally:
        srv.shutdown()
    if not os.path.exists(out) or os.path.getsize(out) == 0:
        sys.exit("Screenshot was not saved")
    print("saved", out)


def do_self_test(path):
    browser = find_browser()
    out = os.path.abspath(path)
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    if not browser:
        result = {"version": 1, "steps": [{"step": s, "passed": False, "detail": "no Chrome/Chromium/Edge found"} for s in ("move", "act", "hud")]}
    else:
        srv, url = start_server()
        try:
            proc = headless(browser, url + "?selftest", ["--dump-dom"], 4000)
        finally:
            srv.shutdown()
        dom = proc.stdout.decode("utf-8", "replace")
        m = re.search(r'<pre id="self-test-result"[^>]*>(.*?)</pre>', dom, re.S)
        try:
            result = json.loads(html.unescape(m.group(1))) if m and m.group(1).strip() else None
        except ValueError:
            result = None
        if not result:
            result = {"version": 1, "steps": [{"step": s, "passed": False, "detail": "the page did not report self-test results"} for s in ("move", "act", "hud")]}
    with open(out, "w", encoding="utf-8") as f:
        json.dump(result, f, indent=2)
    ok = all(s.get("passed") for s in result["steps"])
    print("self-test", "passed" if ok else "failed", "->", out)
    sys.exit(0 if ok else 1)


def main():
    ap = argparse.ArgumentParser(description="Snake 3D")
    ap.add_argument("--screenshot", metavar="FILE.png")
    ap.add_argument("--self-test", dest="self_test", metavar="FILE.json")
    a = ap.parse_args()
    if a.screenshot:
        return do_screenshot(a.screenshot)
    if a.self_test:
        return do_self_test(a.self_test)
    srv, url = start_server()
    print("Snake 3D is running at", url, "- press Ctrl+C to quit")
    webbrowser.open(url)
    try:
        threading.Event().wait()
    except KeyboardInterrupt:
        pass
    finally:
        srv.shutdown()


if __name__ == "__main__":
    main()
