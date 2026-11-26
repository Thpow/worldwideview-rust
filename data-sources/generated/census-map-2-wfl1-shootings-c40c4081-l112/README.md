# Census Map 2 — Shootings

WorldWideView Rust data-source package for `arcgis.c40c408151d4.l112`.

ArcGIS FeatureServer layer 'Shootings' from 'Census Map 2_WFL1'. Map of DC, Maryland, and Virginia showing selected layers from the American Community Survey 2019-2023

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c40c408151d44b75bf2fbf65cf1e3d15
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/Census_Map_2_WFL1/FeatureServer
- Layer: `Shootings` (`esriGeometryPolygon`)
- Owner: `jobrienQ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
