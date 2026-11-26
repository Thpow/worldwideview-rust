# Campus smoking locations

WorldWideView Rust data-source package for `arcgis.59b2884511b5.l0`.

ArcGIS FeatureServer layer 'Smoking Locations' from 'Campus smoking locations'. Locations of smoking areas on Purdue's West Lafayette campus

- ArcGIS item: https://www.arcgis.com/home/item.html?id=59b2884511b540c68a21e699b79508a1
- Service: https://services1.arcgis.com/mLNdQKiKsj5Z5YMN/arcgis/rest/services/Campus_smoking_locations/FeatureServer
- Layer: `Smoking Locations` (`esriGeometryPoint`)
- Owner: `online_purdue`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
