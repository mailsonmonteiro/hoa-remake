#!/usr/bin/env python3
"""
Reimagine the Heroes of Arcana hero cast with Google's Nano Banana, through WaveSpeed.

Runs on your own computer with Python 3.8+ and nothing else to install.
Your WaveSpeed key is read from the WAVESPEED_API_KEY environment variable when
the script runs. The script never prints, logs or saves the key, and only ever
sends it to api.wavespeed.ai.

Typical use (see README.md for the full walkthrough):

  # 1. Free: find each hero's original art in your folders and suggest a mapping
  python3 generate_heroes.py --scan "~/OneDrive/.../Graficos Finais"

  # 2. Free: check prompts, files and the cost estimate without calling the API
  python3 generate_heroes.py --dry-run

  # 3. Paid: generate the five heroes in play, 2 versions each
  export WAVESPEED_API_KEY=...        # type it yourself in your terminal
  python3 generate_heroes.py --variants 2

Docs used (read Dec 16, 2026):
  https://wavespeed.ai/docs/docs-api/google/nano-banana-3/edit
  https://wavespeed.ai/docs/docs-api/google/nano-banana-pro/edit
  https://wavespeed.ai/docs/docs-common-api/media-upload
"""

import argparse
import datetime as _dt
import html
import json
import mimetypes
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

API_BASE = "https://api.wavespeed.ai/api/v3"
API_HOST = "api.wavespeed.ai"
HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_CAST = os.path.join(HERE, "heroes.json")
IMAGE_EXTS = (".png", ".jpg", ".jpeg", ".webp")

# Price per output image in USD, from WaveSpeed's model pages on Dec 16, 2026.
# Only used for the estimate printed before a run; WaveSpeed bills what it bills.
MODELS = {
    "nano-banana-3": {
        "resolutions": {"1k": 0.036, "2k": 0.054, "4k": 0.108, "8k": 0.315},
        "per_reference": 0.0018,
        "transparent": True,
        "max_images": 14,
    },
    "nano-banana-pro": {
        "resolutions": {"1k": 0.126, "2k": 0.126, "4k": 0.216},
        "per_reference": 0.0,
        "transparent": False,
        "max_images": 14,
    },
    "nano-banana-2": {
        "resolutions": {"0.5k": 0.0405, "1k": 0.063, "2k": 0.0945, "4k": 0.126},
        "per_reference": 0.0,
        "transparent": False,
        "max_images": 14,
    },
    "nano-banana": {
        "resolutions": {None: 0.038},
        "per_reference": 0.0,
        "transparent": False,
        "max_images": 10,
    },
}

TERMINAL_FAIL = {"failed", "cancelled", "timeout", "deleted"}


# ---------------------------------------------------------------- key handling

# .env next to this script first, then one folder up (e.g. ~/Developing/hoa/.env
# when the script sits in ~/Developing/hoa/hoa-art/).
ENV_FILES = [os.path.join(HERE, ".env"), os.path.join(os.path.dirname(HERE), ".env")]


def _key_from_env_file():
    """Read WAVESPEED_API_KEY from the first .env file found, if there is one."""
    for env_file in ENV_FILES:
        key = _read_env_file(env_file)
        if key:
            return key
    return ""


def _read_env_file(env_file):
    if not os.path.isfile(env_file):
        return ""
    with open(env_file, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line.startswith("export "):
                line = line[len("export "):].strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            name, value = line.split("=", 1)
            if name.strip() == "WAVESPEED_API_KEY":
                return value.strip().strip('"').strip("'")
    return ""


def get_key():
    key = os.environ.get("WAVESPEED_API_KEY", "").strip() or _key_from_env_file()
    if not key:
        sys.exit(
            "No WaveSpeed key found.\n"
            "Put it in a file named .env next to this script (or one folder up), on one line:\n"
            "  WAVESPEED_API_KEY=your-key-here\n"
            "(copy .env.example to .env and fill it in), or set the\n"
            "WAVESPEED_API_KEY environment variable in this terminal."
        )
    return key


def redact(text, key):
    """Belt and braces: never let the key reach the screen or a file."""
    if key and isinstance(text, str):
        text = text.replace(key, "[key hidden]")
    return text


# ---------------------------------------------------------------- HTTP helpers

def _request(method, url, key=None, body=None, headers=None, timeout=120):
    headers = dict(headers or {})
    host = urllib.parse.urlparse(url).hostname
    if key is not None:
        if host != API_HOST:
            raise RuntimeError("refusing to send the API key to %s" % host)
        headers["Authorization"] = "Bearer " + key
    req = urllib.request.Request(url, data=body, method=method, headers=headers)
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return resp.status, resp.read()
    except urllib.error.HTTPError as e:
        detail = e.read()[:800].decode("utf-8", "replace")
        raise RuntimeError(redact("%s %s -> HTTP %s: %s" % (method, url, e.code, detail), key))


def api_json(method, path, key, payload=None):
    body = json.dumps(payload).encode() if payload is not None else None
    hdrs = {"Content-Type": "application/json"} if body is not None else {}
    _, raw = _request(method, API_BASE + path, key=key, body=body, headers=hdrs)
    data = json.loads(raw.decode("utf-8"))
    if isinstance(data, dict) and data.get("code") not in (None, 200):
        raise RuntimeError(redact("WaveSpeed said: %s" % json.dumps(data)[:800], key))
    return data.get("data", data)


# ---------------------------------------------------------------- upload

def upload_file(path, key):
    """Upload a local image and return a URL WaveSpeed models can read."""
    size = os.path.getsize(path)
    name = os.path.basename(path)
    ctype = mimetypes.guess_type(name)[0] or "application/octet-stream"
    with open(path, "rb") as f:
        blob = f.read()
    try:
        # Recommended flow: ask for an upload ticket, then PUT the bytes (no key on the PUT).
        ticket = api_json("POST", "/media/uploads", key,
                          {"filename": name, "size": size, "content_type": ctype})
        up = ticket["upload"]
        put_headers = {k: str(v) for k, v in (up.get("headers") or {}).items()
                       if k.lower() != "authorization"}
        _request(up.get("method", "PUT").upper(), up["url"], key=None, body=blob,
                 headers=put_headers, timeout=300)
        return ticket["download_url"]
    except Exception as first_error:  # fall back to the older single-request upload
        boundary = uuid.uuid4().hex
        body = b"".join([
            ("--%s\r\n" % boundary).encode(),
            ('Content-Disposition: form-data; name="file"; filename="%s"\r\n' % name).encode(),
            ("Content-Type: %s\r\n\r\n" % ctype).encode(),
            blob,
            ("\r\n--%s--\r\n" % boundary).encode(),
        ])
        try:
            _, raw = _request("POST", API_BASE + "/media/upload/binary", key=key, body=body,
                              headers={"Content-Type": "multipart/form-data; boundary=" + boundary},
                              timeout=300)
        except Exception as second_error:
            raise RuntimeError("upload failed for %s\n  first try: %s\n  second try: %s"
                               % (name, first_error, second_error))
        data = json.loads(raw.decode("utf-8"))
        return data.get("data", data)["download_url"]


# ---------------------------------------------------------------- generation

def build_prompt(cast, hero, transparent):
    parts = [cast["keep_identity"], hero["prompt"], cast["style"]]
    if transparent:
        parts.append("Transparent background, the character fully cut out with clean edges.")
    else:
        parts.append(cast["background_plain"])
    return "\n\n".join(parts)


def build_payload(model, prompt, image_urls, resolution, aspect_ratio):
    payload = {
        "prompt": prompt,
        "images": image_urls,
        "aspect_ratio": aspect_ratio,
        "output_format": "png",
    }
    if model != "nano-banana" and resolution:
        payload["resolution"] = resolution
    if MODELS[model]["transparent"]:
        payload["background"] = "transparent"
    return payload


def submit_and_wait(model, payload, key, timeout_s=600):
    sub = api_json("POST", "/google/%s/edit" % model, key, payload)
    pid = sub["id"]
    start = time.time()
    while True:
        res = api_json("GET", "/predictions/%s/result" % pid, key)
        status = res.get("status")
        if status == "completed":
            return pid, res.get("outputs") or []
        if status in TERMINAL_FAIL:
            raise RuntimeError("prediction %s ended as %s: %s" % (pid, status, res.get("error")))
        if time.time() - start > timeout_s:
            raise RuntimeError("prediction %s still %s after %ss" % (pid, status, timeout_s))
        time.sleep(2)


def download(url, dest):
    if url.startswith("data:"):
        import base64
        dest_data = base64.b64decode(url.split(",", 1)[1])
    else:
        _, dest_data = _request("GET", url, key=None, timeout=300)  # CDN link: never send the key
    with open(dest, "wb") as f:
        f.write(dest_data)


# ---------------------------------------------------------------- scan

def scan(folders, cast):
    files = []
    for folder in folders:
        folder = os.path.expanduser(folder)
        for root, _, names in os.walk(folder):
            for n in names:
                if n.lower().endswith(IMAGE_EXTS):
                    files.append(os.path.join(root, n))
    print("Found %d image files.\n" % len(files))
    for hero in cast["heroes"]:
        kws = [k.lower() for k in hero["scan_keywords"]]
        hits = [p for p in files if any(k in p.lower() for k in kws)]
        # Prefer files whose own name matches, then names that look like a first or default frame.
        def score(p):
            base = os.path.basename(p).lower()
            s = 0
            if any(k in base for k in kws):
                s += 2
            if any(t in base for t in ("default", "idle", "000", "_0.", "-0.", "card", "carta")):
                s += 1
            return -s, len(p)
        hits.sort(key=score)
        tag = "" if hero["in_play"] else "  (unused in the original)"
        print("%s [%s]%s: %d candidate(s)" % (hero["name"], hero["id"], tag, len(hits)))
        for p in hits[:8]:
            print("    " + p)
        if len(hits) > 8:
            print("    ... and %d more" % (len(hits) - 8))
        print()
    print("Pick one file per hero and put its path in source_image in heroes.json.\n"
          "Nothing was uploaded or changed; scanning is free and stays on this computer.")


# ---------------------------------------------------------------- gallery

def write_gallery(out_dir, manifest):
    rows = []
    for item in manifest["results"]:
        src = item.get("source_image") or ""
        src_tag = ('<img src="%s">' % html.escape("file://" + src)) if src else "(no source)"
        imgs = "".join('<img src="%s">' % html.escape(os.path.relpath(p, out_dir))
                       for p in item.get("files", []))
        err = ('<p class="err">%s</p>' % html.escape(item["error"])) if item.get("error") else ""
        rows.append("<tr><th>%s</th><td>%s</td><td>%s%s</td></tr>"
                    % (html.escape(item["name"]), src_tag, imgs, err))
    page = """<!doctype html><meta charset="utf-8"><title>Heroes of Arcana, new cast</title>
<style>body{font-family:system-ui;background:#2b2f36;color:#eee;margin:24px}
table{border-collapse:collapse}td,th{padding:10px;border-bottom:1px solid #444;vertical-align:middle}
img{max-width:260px;max-height:260px;margin:4px;background:repeating-conic-gradient(#555 0 25%%,#666 0 50%%) 50%%/20px 20px}
.err{color:#f88}</style>
<h1>Heroes of Arcana, new cast</h1><p>%s · model %s · %s</p>
<table><tr><th>Hero</th><th>Original</th><th>New</th></tr>%s</table>""" % (
        html.escape(manifest["created_at"]), html.escape(manifest["model"]),
        html.escape(str(manifest["resolution"])), "".join(rows))
    with open(os.path.join(out_dir, "index.html"), "w", encoding="utf-8") as f:
        f.write(page)


# ---------------------------------------------------------------- main

def main():
    ap = argparse.ArgumentParser(description="Reimagine the Heroes of Arcana heroes with Nano Banana on WaveSpeed.")
    ap.add_argument("--cast", default=DEFAULT_CAST, help="heroes.json with prompts and source images")
    ap.add_argument("--scan", nargs="+", metavar="FOLDER", help="list likely original art per hero, then stop (free)")
    ap.add_argument("--heroes", help="comma-separated ids, e.g. archer,mage (default: all heroes in play)")
    ap.add_argument("--include-unused", action="store_true", help="also do Hunter, Barbarian and Fire Mage")
    ap.add_argument("--model", default="nano-banana-3", choices=sorted(MODELS))
    ap.add_argument("--resolution", default="1k", help="1k, 2k, 4k (8k on nano-banana-3; ignored by nano-banana)")
    ap.add_argument("--aspect-ratio", default="1:1")
    ap.add_argument("--variants", type=int, default=1, help="versions per hero (each one is a paid image)")
    ap.add_argument("--style-ref", action="append", default=[], metavar="IMAGE",
                    help="extra reference image for the whole cast's look (repeatable)")
    ap.add_argument("--chain-style", action="store_true",
                    help="after the first hero, also send its first new image as a style reference to the rest")
    ap.add_argument("--out", default=os.path.join(HERE, "output"), help="where to save images")
    ap.add_argument("--dry-run", action="store_true", help="show what would be sent and the cost; no key, no calls")
    ap.add_argument("--yes", action="store_true", help="skip the 'spend this much?' question")
    args = ap.parse_args()

    with open(args.cast, encoding="utf-8") as f:
        cast = json.load(f)

    if args.scan:
        scan(args.scan, cast)
        return

    spec = MODELS[args.model]
    res = None if args.model == "nano-banana" else args.resolution
    if res not in spec["resolutions"]:
        sys.exit("%s does not offer resolution %s; choose from %s"
                 % (args.model, res, ", ".join(str(r) for r in spec["resolutions"])))

    heroes = cast["heroes"]
    if args.heroes:
        wanted = [h.strip() for h in args.heroes.split(",") if h.strip()]
        unknown = set(wanted) - {h["id"] for h in heroes}
        if unknown:
            sys.exit("unknown hero id(s): %s" % ", ".join(sorted(unknown)))
        heroes = [h for h in heroes if h["id"] in wanted]
    elif not args.include_unused:
        heroes = [h for h in heroes if h["in_play"]]

    style_refs = [os.path.expanduser(p) for p in args.style_ref]
    problems = []
    for h in heroes:
        p = os.path.expanduser(h.get("source_image") or "")
        if not p:
            problems.append("%s: source_image is empty in heroes.json" % h["name"])
        elif not os.path.isfile(p):
            problems.append("%s: file not found: %s" % (h["name"], p))
    for p in style_refs:
        if not os.path.isfile(p):
            problems.append("style reference not found: %s" % p)

    n_refs = 1 + len(style_refs) + (1 if args.chain_style else 0)
    per_image = spec["resolutions"][res] + spec["per_reference"] * n_refs
    total = per_image * args.variants * len(heroes)
    print("Model %s, resolution %s, %d hero(es) x %d version(s) = %d image(s)."
          % (args.model, res or "default", len(heroes), args.variants, len(heroes) * args.variants))
    print("Estimated cost: about US$%.2f (WaveSpeed's listed prices on Dec 16, 2026)." % total)
    if MODELS[args.model]["transparent"]:
        print("Backgrounds: transparent.")
    else:
        print("Backgrounds: plain white (this model has no transparent option).")
    for h in heroes:
        print("  - %s: %s" % (h["name"], h.get("source_image") or "(no source yet)"))

    if args.dry_run:
        print("\nPrompt for %s, as it would be sent:\n" % heroes[0]["name"])
        print(build_prompt(cast, heroes[0], MODELS[args.model]["transparent"]))
        if problems:
            print("\nFix these before a real run:\n  " + "\n  ".join(problems))
        print("\nDry run: nothing was sent.")
        return

    if problems:
        sys.exit("Fix these first:\n  " + "\n  ".join(problems))

    key = get_key()
    if not args.yes:
        answer = input("\nSpend about US$%.2f of WaveSpeed credit? [y/N] " % total).strip().lower()
        if answer not in ("y", "yes"):
            print("Stopped. Nothing was sent.")
            return

    stamp = _dt.datetime.now().strftime("%Y%m%d-%H%M%S")
    out_dir = os.path.join(os.path.expanduser(args.out), stamp)
    os.makedirs(out_dir, exist_ok=True)
    manifest = {"created_at": stamp, "model": args.model, "resolution": res,
                "aspect_ratio": args.aspect_ratio, "results": []}

    uploaded = {}

    def url_for(path):
        if path not in uploaded:
            print("    uploading %s" % os.path.basename(path))
            uploaded[path] = upload_file(path, key)
        return uploaded[path]

    chain_ref = None
    for h in heroes:
        print("\n%s" % h["name"])
        src = os.path.expanduser(h["source_image"])
        item = {"id": h["id"], "name": h["name"], "source_image": src, "files": [],
                "prediction_ids": [], "prompt": build_prompt(cast, h, MODELS[args.model]["transparent"])}
        try:
            refs = [url_for(src)] + [url_for(p) for p in style_refs]
            if chain_ref:
                refs.append(url_for(chain_ref))
            prompt = item["prompt"]
            if len(refs) > 1:
                prompt = ("The first image is this character's original art. The other image(s) show "
                          "the new art style of the cast: match their rendering, line weight and colour "
                          "treatment, but draw the character from the first image.\n\n" + prompt)
            for v in range(1, args.variants + 1):
                payload = build_payload(args.model, prompt, refs, res, args.aspect_ratio)
                pid, outputs = submit_and_wait(args.model, payload, key)
                item["prediction_ids"].append(pid)
                for i, out_url in enumerate(outputs):
                    suffix = "" if len(outputs) == 1 else "_%d" % (i + 1)
                    dest = os.path.join(out_dir, "%s_v%d%s.png" % (h["id"], v, suffix))
                    download(out_url, dest)
                    item["files"].append(dest)
                    print("    saved %s" % os.path.relpath(dest, os.getcwd()))
            if args.chain_style and chain_ref is None and item["files"]:
                chain_ref = item["files"][0]
        except Exception as e:  # keep going with the other heroes
            item["error"] = redact(str(e), key)
            print("    failed: %s" % item["error"])
        manifest["results"].append(item)
        with open(os.path.join(out_dir, "manifest.json"), "w", encoding="utf-8") as f:
            json.dump(manifest, f, indent=2)

    write_gallery(out_dir, manifest)
    done = sum(len(r["files"]) for r in manifest["results"])
    failed = [r["name"] for r in manifest["results"] if r.get("error")]
    print("\nDone: %d image(s) in %s" % (done, out_dir))
    print("Open index.html there to compare old and new side by side.")
    if failed:
        print("Failed: %s (see manifest.json)" % ", ".join(failed))


if __name__ == "__main__":
    main()
