# NDOW Big Game Distributions — Occupied Black Bear Distribution

WorldWideView Rust data-source package for `arcgis.7ddbbb7934a0.l1`.

ArcGIS FeatureServer layer 'Occupied_Black_Bear_Distribution' from 'NDOW Big Game Distributions'. Maps depicting the occupied seasonal habitat distributions and movement corridors of Nevada big game species.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ddbbb7934a04de09c75d7c3a8b1ff5d
- Service: https://services.arcgis.com/RyxlXSfFi87rAosq/arcgis/rest/services/NDOWBigGameDistributions/FeatureServer
- Layer: `Occupied_Black_Bear_Distribution` (`esriGeometryPolygon`)
- Owner: `NDOW_DEV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
