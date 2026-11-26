# Iran Today — World Countries

WorldWideView Rust data-source package for `arcgis.6b860fce1ee9.l0`.

ArcGIS FeatureServer layer 'World_Countries' from 'Iran Today'. World Countries represents the boundaries for the countries of the world. The current boundaries, as they existed in 2023, are provided by Garmin International, Inc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b860fce1ee94357be697cfa14ae1677
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Countries/FeatureServer
- Layer: `World_Countries` (`esriGeometryPolygon`)
- Owner: `vgagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
