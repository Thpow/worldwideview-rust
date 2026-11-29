# Local Plugins

This directory is the local development workspace for plugin frontends — plugins
developed here are not committed to the repository.

## Quick Start

```bash
# Scaffold a new plugin
wwv create

# Watch local-plugins/ and hot-reload into web/plugins-local/
wwv watch
```

## How It Works

1. `wwv create` scaffolds a plugin package here with a `worldwideview` manifest
   block in `package.json`.
2. `wwv sync` (or the `wwv watch` daemon) discovers each plugin, skips builds
   whose `dist/frontend.mjs` is still fresh, and delegates bundling to Vite via
   a generated config mirroring the upstream external-globals contract.
3. Built bundles are copied to `web/plugins-local/<id>/` with a generated
   `plugin.json` manifest.
4. The marketplace `load` and `sideload` routes auto-discover
   `web/plugins-local/` when running a debug build or with `WWV_PLUGIN_DEV=true`.
5. Everything in this directory is gitignored except `.gitkeep` and this README.

## Property Conventions

Use the SDK property tag helpers to give the Intel panel rich rendering for
dates, URLs, images, and video. Without them, values display as plain text.

```ts
import { dtProp, urlProp, imageProp, videoProp } from "@worldwideview/wwv-plugin-sdk";

properties: {
    // Dates — pass ISO 8601 strings
    updated_at:  dtProp(item.timestamp ?? null),
    // External links
    source_url:  urlProp(item.url ?? null),
    // Images
    preview:     imageProp(item.image_url ?? null),
    // Video/streams
    live_stream: videoProp(item.stream_url ?? null),
    // Plain values — no helper needed
    name:  item.name,
    count: item.count,
}
```

All helpers are null-safe — passing `null` or `undefined` returns `null`, which
the panel skips.

## Publishing to NPM

When your plugin is ready to share, publish it directly to NPM from the root
directory:

```bash
wwv publish <plugin-name> [--org <your-org>]
```
