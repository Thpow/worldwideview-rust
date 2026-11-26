# Third-Party Notices

## Natural Earth II imagery

The low-resolution Natural Earth II tileset under `web/assets/natural-earth-ii` is derived from public-domain Natural Earth data and distributed with CesiumJS. The imagery is used for local development/self-hosted rendering so browser clients do not depend on cross-origin imagery assets.

Natural Earth data is public domain: https://www.naturalearthdata.com/

CesiumJS is distributed under the Apache License 2.0: https://github.com/CesiumGS/cesium/blob/main/LICENSE.md

## CesiumJS runtime

The initial browser shell loads the CesiumJS runtime from the official Cesium CDN. A production parity build should vendor or otherwise reproducibly package the runtime instead of depending on a mutable third-party network location.
