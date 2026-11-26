# RH GEOS450 Assignment1 — Habitat ALaPeche

WorldWideView Rust data-source package for `arcgis.9d8b526d64c9.l3`.

ArcGIS FeatureServer layer 'Habitat_ALaPeche' from 'RH_GEOS450_Assignment1'. This feature layer shows GPS-tracked wolf movement patterns in the Canadian Rockies between 2001 and 2011. The data includes individual wolf locations and movement paths across protected areas, land cover types, and human infrastructure.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d8b526d64c94f38b938141e2fb4b367
- Service: https://services.arcgis.com/xYjDUN35YwdCEcMm/arcgis/rest/services/RH_GEOS450_Assignment1/FeatureServer
- Layer: `Habitat_ALaPeche` (`esriGeometryPoint`)
- Owner: `BGIS_ON_W24_RomaneHazette`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
