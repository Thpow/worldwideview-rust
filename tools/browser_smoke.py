#!/usr/bin/env python3
"""CDP smoke validation for the Rust/WASM browser shell.

Requires a running wwv-server, Chrome with --remote-debugging-port, and the
Python websocket-client package. This is intentionally dependency-light for
developer validation; it is not part of the Rust build.
"""
import argparse
import json
import time
import urllib.request

import websocket


class Cdp:
    def __init__(self, port: int, url_substring: str):
        pages = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json/list"))
        page = next(
            (p for p in pages if p.get("type") == "page" and url_substring in p.get("url", "")),
            next((p for p in pages if p.get("type") == "page"), None),
        )
        if not page:
            raise RuntimeError("no debuggable browser page found")
        self.ws = websocket.create_connection(page["webSocketDebuggerUrl"], timeout=30)
        self.next_id = 0
        self.cmd("Page.enable")
        self.cmd("Runtime.enable")

    def cmd(self, method, params=None):
        self.next_id += 1
        self.ws.send(json.dumps({"id": self.next_id, "method": method, "params": params or {}}))
        while True:
            message = json.loads(self.ws.recv())
            if message.get("id") == self.next_id:
                if "error" in message:
                    raise RuntimeError(message["error"])
                return message

    def eval(self, expression):
        result = self.cmd(
            "Runtime.evaluate",
            {"expression": expression, "awaitPromise": True, "returnByValue": True},
        )
        payload = result.get("result", {})
        if payload.get("exceptionDetails"):
            raise RuntimeError(payload["exceptionDetails"])
        return payload.get("result", {}).get("value")

    def navigate(self, url):
        self.cmd("Page.navigate", {"url": url})

    def close(self):
        self.ws.close()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://127.0.0.1:18099/")
    parser.add_argument("--cdp-port", type=int, default=29229)
    parser.add_argument("--boot-timeout", type=float, default=35)
    args = parser.parse_args()

    host = args.url.split("//", 1)[-1].split("/", 1)[0]
    cdp = Cdp(args.cdp_port, host)
    cdp.navigate(args.url)
    deadline = time.time() + args.boot_timeout
    ready = False
    while time.time() < deadline:
        ready = bool(
            cdp.eval(
                "Boolean(window.WwvWasmBridge && window.WwvCesiumBridge && window.WwvCesiumBridge.getViewer && window.WwvCesiumBridge.getViewer())"
            )
        )
        if ready:
            break
        time.sleep(0.5)
    if not ready:
        raise RuntimeError("application did not become ready")

    result = cdp.eval(
        r"""
(async () => {
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const checks = [];
  const check = (name, pass, detail) => checks.push({ name, pass: Boolean(pass), detail });
  const q = (selector) => document.querySelector(selector);
  const qa = (selector) => [...document.querySelectorAll(selector)];
  const visible = (el) => el && !el.classList.contains('hidden') && getComputedStyle(el).display !== 'none';
  for (let i = 0; i < 40 && !q('#bootOverlay')?.classList.contains('boot-overlay--hidden'); i++) await sleep(250);
  await sleep(500);

  const viewer = window.WwvCesiumBridge.getViewer();
  check('cesium viewer initialized', Boolean(viewer && viewer.scene && viewer.entities));
  check('boot overlay dismissed', q('#bootOverlay')?.classList.contains('boot-overlay--hidden'), q('#bootOverlay')?.className);
  check('wasm bridge exported', typeof window.WwvWasmBridge?.selectEntity === 'function' && typeof window.WwvWasmBridge?.globeReady === 'function');
  check('plugin stream debug matrix exported', typeof window.wwvDebugConnections === 'function');
  check('entity count rendered', Number(q('#entityCount')?.textContent.replace(/\D/g, '') || 0) > 0, q('#entityCount')?.textContent);
  check('camera stats desktop present', Boolean(q('.camera-stats')));
  check('camera stats mobile present', Boolean(q('.mobile-camera-stats')));
  check('timeline controls present', Boolean(q('#timelinePanel') && q('#timelinePlay') && q('#timelineTrack')));
  check('resize handles present', Boolean(q('#leftPanelResizeHandle') && q('#rightPanelResizeHandle') && q('#bottomPanelResizeHandle')));

  const layerCount = qa('.layer-item').length;
  const categories = qa('.layer-category-label').length;
  check('grouped layer list rendered', layerCount >= 2 && categories >= 1, `${layerCount} layers/${categories} categories`);

  q('#tabImagery')?.click();
  await sleep(50);
  check('imagery tab activates', q('#tabImagery')?.classList.contains('panel-tab--active') && visible(q('#imageryTab')));
  check('graphics settings complete', Boolean(q('#gfxResolution') && q('#gfxAntiAliasing') && q('#gfxTileDetail') && q('#gfxWeather') && q('#gfxReset')));
  q('#tabLayers')?.click();
  await sleep(50);
  check('layers tab restores', q('#tabLayers')?.classList.contains('panel-tab--active') && visible(q('#layersTab')));

  const layerSelector = '[data-plugin-id="earthquakes"]';
  const firstLayer = q(layerSelector);
  const firstId = firstLayer?.dataset.pluginId || 'unknown';
  const layerOn = () => q(layerSelector)?.querySelector('.layer-item__toggle')?.classList.contains('layer-item__toggle--on');
  const initialToggle = layerOn();
  q(layerSelector)?.querySelector('.layer-item__toggle')?.click();
  await sleep(250);
  const toggled = layerOn();
  q(layerSelector)?.querySelector('.layer-item__toggle')?.click();
  await sleep(250);
  const restored = layerOn();
  check('layer item toggle interaction', toggled !== initialToggle && restored === initialToggle, `${firstId}: ${initialToggle}->${toggled}->${restored}`);

  q('#searchInput').value = 'iss';
  q('#searchInput').dispatchEvent(new Event('input', { bubbles: true }));
  await sleep(700);
  const suggestions = qa('#searchDropdown *').length;
  check('search suggestions render', suggestions > 0, `${suggestions} nodes`);
  q('#searchInput').value = '';
  q('#searchInput').dispatchEvent(new Event('input', { bubbles: true }));
  q('#searchInput').blur();

  q('#configTabAi')?.click();
  await sleep(100);
  check('AI intelligence tab activates', q('#configTabAi')?.classList.contains('panel-tab--active') && visible(q('#configAiTab')));
  q('#configTabOverlay')?.click();
  await sleep(100);
  check('cache and limits controls activate', visible(q('#configOverlayTab')) && Boolean(q('#cacheEnabled') && q('#cacheMaxAge') && q('#maxConcurrentRequests') && q('#retryAttempts')));
  q('#configTabIntel')?.click();

  let earthquakes = window.WwvWasmBridge.layerEntitiesJson?.('earthquakes') || [];
  for (let i = 0; i < 20 && earthquakes.length === 0; i++) {
    await sleep(250);
    earthquakes = window.WwvWasmBridge.layerEntitiesJson?.('earthquakes') || [];
  }
  const quake = earthquakes[0];
  if (quake) {
    window.WwvWasmBridge.selectEntity(`${quake.pluginId}/${quake.id}`);
    await sleep(200);
    const intelText = q('#configIntelContent')?.textContent || '';
    check('entity selection renders intel', intelText.includes(quake.label || quake.id) && intelText.includes('Latitude'), quake.id);
    window.WwvWasmBridge.selectEntity('');
    await sleep(100);
  } else {
    check('entity selection renders intel', false, 'no earthquake entity');
  }

  const lat = q('#cameraLat')?.textContent || '';
  const fps = q('#cameraFps')?.textContent || '';
  check('camera HUD receives values', /^-?\d+\.\d+/.test(lat) && /^\d+/.test(fps), `${lat}/${fps}`);

  const leftPanel = q('#leftPanel');
  const handle = q('#leftPanelResizeHandle');
  const beforeWidth = leftPanel?.style.width || getComputedStyle(document.documentElement).getPropertyValue('--left-sidebar-width');
  handle?.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, clientX: 280 }));
  window.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: 360 }));
  window.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  await sleep(50);
  const resizedWidth = leftPanel?.style.width || '';
  handle?.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, clientX: 360 }));
  window.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: 280 }));
  window.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  await sleep(50);
  const restoredWidth = leftPanel?.style.width || '';
  check('left panel drag resize', resizedWidth === '360px' && restoredWidth === '280px', `${beforeWidth}->${resizedWidth}->${restoredWidth}`);

  const manifests = await fetch('/api/plugins/manifests').then((r) => r.ok ? r.json() : []).catch(() => []);
  check('plugin manifests API responds', Array.isArray(manifests) && manifests.length > 0, `${manifests.length || 0} manifests`);
  const configText = await fetch('/api/public-config.js').then((r) => r.text()).catch(() => '');
  check('engine config emitted', configText.includes('WWV_ENGINE_CONFIG') && configText.includes('localEnginePort'));

  q('#openGeojsonImport').click();
  await sleep(100);
  check('geojson file method default', !q('#geojsonFilePane').classList.contains('hidden') && q('#geojsonTextPane').classList.contains('hidden'));
  q('#geojsonMethodPaste').click();
  await sleep(80);
  check('geojson paste method switches pane', q('#geojsonFilePane').classList.contains('hidden') && !q('#geojsonTextPane').classList.contains('hidden'));
  q('#geojsonCancel').click();
  await sleep(80);

  q('#openFeedback').click();
  await sleep(150);
  check('feedback dialog opens', !q('#feedbackOverlay').classList.contains('hidden'));
  q('#feedbackDescription').value = 'Feedback smoke description';
  q('#feedbackDescription').dispatchEvent(new Event('input', { bubbles: true }));
  await sleep(100);
  check('feedback validation enables submit', !q('#feedbackSubmit').disabled, q('#feedbackCharCount').textContent);
  q('#feedbackOverlay').click();
  await sleep(120);
  check('feedback overlay click closes dialog', q('#feedbackOverlay').classList.contains('hidden'));

  const errors = window.__WWV_ERRORS__ || [];
  check('no page errors', errors.length === 0, errors.join(' | ') || 'none');
  return { pass: checks.every((c) => c.pass), checks, url: location.href };
})()
"""
    )
    cdp.close()
    print(json.dumps(result, indent=2))
    if not result or not result.get("pass"):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
