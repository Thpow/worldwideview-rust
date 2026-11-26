# Potable Water Pipe — WATER PIPE Potable

WorldWideView Rust data-source package for `arcgis.58b7b12741f2.l0`.

ArcGIS FeatureServer layer 'WATER_PIPE_POTABLE' from 'Potable_Water_Pipe'. This layer shows underground potable water pipes on the Gold Coast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58b7b12741f24ac49eb1ddc968ceb1f2
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Potable_Water_Pipe/FeatureServer
- Layer: `WATER_PIPE_POTABLE` (`esriGeometryPolyline`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
