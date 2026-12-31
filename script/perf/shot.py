#!/usr/bin/env python3
# Views of the running web app, each a PNG, in a Chrome of its own with no window. A
# development build (`make web`) takes the sky's hour too, which holds the light still.
#
#   ./script/perf/shot.py <url> <dir> <name>=<view>...
#
# A view is what `pxl.view.go` takes, as JSON (ts/client/src/ui/feature/debug/console.ts), and
# adds to the one before it:
#
#   ./script/perf/shot.py http://localhost:8081 tmp/shot \
#     'street={"lon":127.11,"lat":37.35,"settings":{"sky_time":"noon"}}' \
#     'low={"tilt":40}'
#
# A view may hold keys as well, by their `code`, each for its seconds and one group after the
# other, once the rest of it has settled; the picture is taken as the last group is let go:
#
#     'drive={"keys":[["KeyF",0.1],["KeyW",3],["KeyW+KeyA",1]]}'

import json
import os
import sys
import time

import mac
from chrome import Page

# The longest the page may take to put its console up, and how long a view is
# given to arrive and be drawn.
BOOT_S = 60
SETTLE_S = float(os.environ.get("SETTLE_S", "12"))


# What the page warns of, and its workers, the core's log among them (xpute-runtime-web
# worker.ts `log`), kept from the page's first line.
CONSOLE_HOOK = """globalThis.warn_msgs = [];
for (const k of ["warn", "error"]) {
  const say = console[k];
  console[k] = (...a) => { warn_msgs.push(a.map(String).join(" ")); say(...a); };
}
const WARN = 3;
globalThis.Worker = class extends Worker {
  constructor(...a) {
    super(...a);
    this.addEventListener("message", ({ data }) => {
      if (data?.kind === "log" && data.level >= WARN) warn_msgs.push(`[${data.context}] ${data.msg}`);
    });
  }
};
addEventListener("error", (e) => warn_msgs.push(e.message));
addEventListener("unhandledrejection", (e) => warn_msgs.push(String(e.reason)));"""


def booted(page):
    try:
        return page.ev("!!globalThis.pxl")
    except RuntimeError:
        return False  # between two documents


def press(page, codes, press_s):
    for kind in ("rawKeyDown", "keyUp"):
        for code in codes.split("+"):
            page.send("Input.dispatchKeyEvent", {"type": kind, "code": code, "key": code[-1].lower()})
        if kind == "rawKeyDown":
            time.sleep(press_s)


def main(url, out, *views):
    os.makedirs(out, exist_ok=True)
    mac.hold()
    page = Page("about:blank", "--headless=new")
    try:
        page.send("Page.enable")
        page.send("Page.addScriptToEvaluateOnNewDocument", {"source": CONSOLE_HOOK})
        page.send("Page.navigate", {"url": url})
        end = time.monotonic() + BOOT_S
        while not booted(page):
            if time.monotonic() > end:
                raise SystemExit("the app did not boot")
            time.sleep(0.5)
        time.sleep(SETTLE_S)
        for view in views:
            name, _, go = view.partition("=")
            step = json.loads(go)
            keys = step.pop("keys", [])
            if step:
                page.ev(f"pxl.view.go({json.dumps(step)})")
                time.sleep(SETTLE_S)
            for codes, press_s in keys:
                press(page, codes, press_s)
            path = os.path.join(out, f"{name}.png")
            page.shot(path)
            print(path)
    finally:
        try:
            for line in page.ev("globalThis.warn_msgs ?? []"):
                print(line[:300], file=sys.stderr)
        finally:
            page.close()


if __name__ == "__main__":
    main(*sys.argv[1:])
