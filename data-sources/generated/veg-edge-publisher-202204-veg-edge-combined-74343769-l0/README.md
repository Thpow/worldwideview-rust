# Veg Edge publisher 202204 — Veg Edge combined

WorldWideView Rust data-source package for `arcgis.743437690832.l0`.

ArcGIS FeatureServer layer 'Veg_Edge_combined' from 'Veg_Edge_publisher_202204'. Vegetation edge from various sources (satellite, aerial, drone, ground survey etc). This version is hosted from Nevis, and is the preferred data set.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7434376908324070b2b236daab7a9c90
- Service: https://services1.arcgis.com/LM9GyVFsughzHdbO/arcgis/rest/services/Veg_Edge_publisher_202204/FeatureServer
- Layer: `Veg_Edge_combined` (`esriGeometryPolyline`)
- Owner: `alistair.rennie_snh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
