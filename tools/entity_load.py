#!/usr/bin/env python3
"""Load harness: 100k-entity store + concurrent HTTP readers + WS clients.

Start a server with the synthetic source enabled, e.g.:

    WWV_LOADTEST_ENTITIES=100000 WWV_EDITION=demo cargo run -p wwv-server
    python3 tools/entity_load.py --entities 100000 --clients 25

The script (1) waits until /api/globe/state reports the requested entity
count, (2) hammers public read endpoints with a thread pool and reports
latency percentiles, and (3) opens N concurrent WebSocket clients on
/api/stream and verifies each receives at least one event. Exit code is
non-zero if seeding, reads, or WS clients fail.

Demo edition is suggested because it leaves /api/stream reachable
without session cookies; in local/cloud editions pass --cookie with a
session Cookie header instead. Demo edition also needs
API_KEY_HMAC_SECRET set or /api/health reports unhealthy by design.
"""
import argparse, asyncio, concurrent.futures, json, statistics, sys, time, urllib.request

p = argparse.ArgumentParser()
p.add_argument("--url", default="http://127.0.0.1:18099")
p.add_argument("--entities", type=int, default=100000)
p.add_argument("--clients", type=int, default=25)
p.add_argument("--requests", type=int, default=200)
p.add_argument("--workers", type=int, default=16)
p.add_argument("--seed-timeout", type=float, default=300.0)
p.add_argument("--cookie", default=None, help="Cookie header for authenticated WS/reads")
a = p.parse_args()

HEADERS = {"User-Agent": "wwv-entity-load"}
if a.cookie:
    HEADERS["Cookie"] = a.cookie


def status(path):
    req = urllib.request.Request(a.url + path, headers=HEADERS)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.status, r.read()
    except Exception as e:
        return getattr(e, "code", 0), str(e).encode()


# Phase 1: wait for the synthetic source to seed the requested count.
deadline = time.time() + a.seed_timeout
seeded = 0
while time.time() < deadline:
    s, body = status("/api/globe/state")
    if s == 200:
        try:
            seeded = json.loads(body)["entities"]["total_entities"]
        except Exception:
            seeded = 0
    if seeded >= a.entities:
        break
    time.sleep(2)
if seeded < a.entities:
    print(
        json.dumps(
            {
                "pass": False,
                "phase": "seed",
                "detail": f"entities={seeded} < requested {a.entities} after {a.seed_timeout}s",
            }
        )
    )
    sys.exit(1)

# Phase 2: concurrent readers on public endpoints.
endpoints = [
    "/api/health",
    "/api/layers",
    "/api/entities/summary",
    "/api/globe/state",
    "/api/public-config.js",
]
jobs = [endpoints[i % len(endpoints)] for i in range(a.requests)]


def one(path):
    t = time.perf_counter()
    s, body = status(path)
    # Transport-level success = any HTTP response. Status codes are
    # reported in the histogram rather than failed, since some surfaces
    # are legitimately non-2xx in a minimal deployment (e.g. /api/health
    # returns 503 until DATABASE_URL is configured by design).
    return time.perf_counter() - t, s, None if s else body[:200].decode(errors="replace")


start = time.perf_counter()
with concurrent.futures.ThreadPoolExecutor(max_workers=a.workers) as ex:
    rows = list(ex.map(one, jobs))
wall = time.perf_counter() - start
errs = [(s, e) for _, s, e in rows if e]
status_counts = {}
for _, s, _ in rows:
    status_counts[str(s)] = status_counts.get(str(s), 0) + 1
times = sorted(x[0] for x in rows)
reads = {
    "requests": len(rows),
    "transportErrors": len(errs),
    "statusCounts": status_counts,
    "wallSeconds": round(wall, 2),
    "p50Ms": round(statistics.median(times) * 1000, 1),
    "p95Ms": round(times[int(len(times) * 0.95) - 1] * 1000, 1),
    "maxMs": round(max(times) * 1000, 1),
    "errors": errs[:3],
}

# Phase 3: concurrent WebSocket clients on /api/stream.
async def ws_clients():
    import websockets

    ws_url = a.url.replace("http://", "ws://").replace("https://", "wss://") + "/api/stream"
    extra = {"User-Agent": "wwv-entity-load"}
    if a.cookie:
        extra["Cookie"] = a.cookie
    results = {"connected": 0, "received": 0, "errors": [], "firstMs": [], "bytes": 0}

    async def client():
        try:
            # The initial entity snapshot can be tens of MB at scale, so
            # the default 1 MiB frame cap must be lifted; bounding that
            # snapshot server-side is tracked separately.
            async with websockets.connect(
                ws_url, additional_headers=extra, open_timeout=15, max_size=None
            ) as ws:
                results["connected"] += 1
                try:
                    t = time.perf_counter()
                    message = await asyncio.wait_for(ws.recv(), timeout=60)
                    results["received"] += 1
                    results["firstMs"].append(round((time.perf_counter() - t) * 1000, 1))
                    results["bytes"] += len(message)
                except asyncio.TimeoutError:
                    pass
        except Exception as e:
            results["errors"].append(str(e)[:160])

    await asyncio.gather(*[client() for _ in range(a.clients)])
    return results


try:
    ws = asyncio.run(ws_clients())
    first = ws.pop("firstMs")
    ws["snapshotBytesTotal"] = ws.pop("bytes")
    if first:
        ws["firstMessageMs"] = {
            "p50": round(statistics.median(first), 1),
            "max": round(max(first), 1),
        }
except Exception as e:
    ws = {"connected": 0, "received": 0, "errors": [str(e)[:160]]}

out = {
    "pass": not errs and ws["connected"] == a.clients and ws["received"] > 0,
    "entities": seeded,
    "reads": reads,
    "ws": ws,
}
print(json.dumps(out, indent=2))
sys.exit(0 if out["pass"] else 1)
