# Patagonian Glaciers (Patice) — Glaciers

WorldWideView Rust data-source package for `arcgis.41e357a89a5a.l0`.

ArcGIS FeatureServer layer 'Glaciers' from 'Patagonian Glaciers (PATICE)'. The PATICE database includes information on around 1000 glaciers in Patagonia today.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41e357a89a5a4add8ff6a0824dbc83eb
- Service: https://services5.arcgis.com/AfAsr0V4hHFWm0h5/arcgis/rest/services/Patagonian_Glaciers_(PATICE)/FeatureServer
- Layer: `Glaciers` (`esriGeometryPolygon`)
- Owner: `Bethan.Davies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
