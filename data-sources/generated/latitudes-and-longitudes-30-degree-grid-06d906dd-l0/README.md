# Latitudes and Longitudes — 30 degree grid

WorldWideView Rust data-source package for `arcgis.06d906dd726f.l0`.

ArcGIS FeatureServer layer '30 degree grid' from 'Latitudes and Longitudes'. The latitude and longitude lines help us navigate and describe the Earth.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=06d906dd726f45548b9dd83f2b6c0654
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Latitude_and_Longitude_Grids/FeatureServer
- Layer: `30 degree grid` (`esriGeometryPolyline`)
- Owner: `sappleton_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
