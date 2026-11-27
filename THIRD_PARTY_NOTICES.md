# Third-Party Notices

## Natural Earth II imagery

The low-resolution Natural Earth II tileset under `web/vendor/cesium/Assets/Textures/NaturalEarthII` is derived from public-domain Natural Earth data and distributed with CesiumJS. The imagery is vendored for local development/self-hosted rendering so browser clients do not depend on cross-origin imagery assets.

Natural Earth data is public domain: https://www.naturalearthdata.com/

CesiumJS is distributed under the Apache License 2.0: https://github.com/CesiumGS/cesium/blob/main/LICENSE.md

## CesiumJS runtime

The browser shell vendors the CesiumJS 1.143 runtime under `web/vendor/cesium` so the application is self-hosted and its web workers, widgets, textures, and rendering assets resolve same-origin. The upstream Cesium license is preserved at `web/vendor/cesium/LICENSE.md`.

## hls.js

Vendored from the hls.js project (Apache License 2.0). License text: `web/vendor/hls/LICENSE`.

## Lucide

Vendored from the Lucide project v0.525.0 (ISC License). The vendored browser bundle is used for plugin icon resolution and is preserved at `web/vendor/lucide/lucide.bundle.mjs`.

## Resium

Vendored from the Resium project v1.24.0 (MIT License). The vendored browser bundle is used for dynamic-plugin host interoperability and is preserved at `web/vendor/resium/resium.bundle.mjs`.
