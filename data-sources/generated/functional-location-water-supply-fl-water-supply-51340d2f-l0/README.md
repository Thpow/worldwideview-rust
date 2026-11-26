# Functional Location Water Supply — FL WATER Supply

WorldWideView Rust data-source package for `arcgis.51340d2fba40.l0`.

ArcGIS FeatureServer layer 'FL_WATER_SUPPLY' from 'Functional Location Water Supply'. Shows the functional location of water supply districts within the CoGC area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51340d2fba404bd4bc0ceb469e6b9287
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Functional_Location_Water_Supply/FeatureServer
- Layer: `FL_WATER_SUPPLY` (`esriGeometryPolygon`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
