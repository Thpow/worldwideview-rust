# Latitudes and Longitudes — 30 degree grid (mm.atlas)

WorldWideView Rust data-source package for `arcgis.a1a9172d2618.l0`.

ArcGIS FeatureServer layer '30 degree grid' from 'Latitudes and Longitudes'. The latitude and longitude lines help you navigate and describe the Earth.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1a9172d26184eaa8ab5ae3dcc6091f1
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Latitude_and_Longitude_Grids/FeatureServer
- Layer: `30 degree grid` (`esriGeometryPolyline`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
