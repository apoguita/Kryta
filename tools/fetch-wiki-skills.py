#!/usr/bin/env python3
"""Fetch the source text of every Guild Wars Wiki skill page, in as few calls
as possible, and save the raw answers to disk.

It asks the wiki's query interface for every page that uses the skill form
("Template:Skill infobox") together with that page's source text, 50 pages per
call. It never parses anything: each raw answer is written to a file and all
reading of the data happens later, offline.

Safety rules built in:
  - one call at a time, with a fixed wait between calls (default 15 seconds)
  - a hard cap on calls per run (default 100)
  - every answer is saved before the next call is made
  - a run can be stopped and started again; it continues where it stopped and
    never asks again for something already on disk
  - any error, "slow down" answer or unexpected reply stops the run at once;
    there are no automatic retries

Usage:
  python tools/fetch-wiki-skills.py --dry-run     show the first call, send nothing
  python tools/fetch-wiki-skills.py               run (or continue) the fetch
"""

import argparse
import gzip
import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import NoReturn

API = "https://wiki.guildwars.com/api.php"
USER_AGENT = "gw-skill-data-fetch/1.0 (one-off low-rate research fetch; python urllib)"
TEMPLATE = "Template:Skill infobox"

BASE_PARAMS = {
    "action": "query",
    "format": "json",
    "formatversion": "2",
    "maxlag": "5",
    "generator": "embeddedin",
    "geititle": TEMPLATE,
    "geinamespace": "0",
    "geilimit": "50",
    "prop": "revisions",
    "rvprop": "content",
    "rvslots": "main",
}


def stop(message: str) -> NoReturn:
    print("STOPPED: " + message)
    print("Nothing was retried. Saved files are intact; run again later to continue.")
    sys.exit(1)


def call(params: dict) -> tuple[bytes, dict]:
    url = API + "?" + urllib.parse.urlencode(params)
    request = urllib.request.Request(
        url, headers={"User-Agent": USER_AGENT, "Accept-Encoding": "gzip"}
    )
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            raw = response.read()
            if response.headers.get("Content-Encoding", "") == "gzip":
                raw = gzip.decompress(raw)
            if response.headers.get("Retry-After"):
                stop("the wiki asked us to wait (Retry-After: %s)" % response.headers["Retry-After"])
    except urllib.error.HTTPError as error:
        stop("the wiki answered HTTP %s %s (Retry-After: %s)"
             % (error.code, error.reason, error.headers.get("Retry-After")))
    except (urllib.error.URLError, TimeoutError, OSError) as error:
        stop("network problem: %s" % error)
    try:
        data = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        stop("the answer was not JSON (first bytes: %r)" % raw[:200])
    return raw, data


def main() -> None:
    default_out = Path(__file__).resolve().parent.parent / "research" / "wiki-skills"
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", type=Path, default=default_out, help="folder for the raw answers")
    parser.add_argument("--delay", type=float, default=15.0, help="seconds to wait between calls (minimum 5)")
    parser.add_argument("--max-calls", type=int, default=100, help="most calls this run may make")
    parser.add_argument("--dry-run", action="store_true", help="print the first call and exit; sends nothing")
    args = parser.parse_args()

    if args.delay < 5.0:
        stop("--delay below 5 seconds is refused")

    out: Path = args.out
    state_path = out / "state.json"
    state = {"calls": 0, "pages": 0, "continue": None, "done": False}
    if state_path.exists():
        state = json.loads(state_path.read_text(encoding="utf-8"))

    if state["done"]:
        print("Already complete: %d calls, %d page entries in %s" % (state["calls"], state["pages"], out))
        return

    params = dict(BASE_PARAMS)
    if state["continue"]:
        params.update(state["continue"])

    if args.dry_run:
        print("Would save into: %s" % out)
        print("Calls already made in earlier runs: %d" % state["calls"])
        print("Next call:")
        print("  " + API + "?" + urllib.parse.urlencode(params))
        print("Wait between calls: %.0f s, cap this run: %d calls" % (args.delay, args.max_calls))
        return

    out.mkdir(parents=True, exist_ok=True)
    made = 0
    while made < args.max_calls:
        if made > 0:
            time.sleep(args.delay)

        raw, data = call(params)
        made += 1

        if "error" in data:
            stop("the wiki returned an error: %s" % json.dumps(data["error"])[:300])

        pages = data.get("query", {}).get("pages", [])
        if not pages:
            stop("the answer held no pages; the request shape may be wrong for this wiki")

        number = state["calls"] + 1
        (out / ("batch-%04d.json" % number)).write_bytes(raw)

        with_text = sum(1 for page in pages if page.get("revisions"))
        state["calls"] = number
        state["pages"] += len(pages)
        state["continue"] = data.get("continue")
        state["done"] = "continue" not in data
        state_path.write_text(json.dumps(state, indent=1), encoding="utf-8")

        print("call %d: %d pages (%d with text), %d page entries so far"
              % (number, len(pages), with_text, state["pages"]))
        if "warnings" in data:
            print("  wiki warning: %s" % json.dumps(data["warnings"])[:300])

        if state["done"]:
            print("COMPLETE: %d calls, %d page entries, saved in %s" % (number, state["pages"], out))
            return

        params = dict(BASE_PARAMS)
        params.update(state["continue"])

    print("Reached the cap of %d calls for this run; not finished. Run again to continue." % args.max_calls)


if __name__ == "__main__":
    main()
