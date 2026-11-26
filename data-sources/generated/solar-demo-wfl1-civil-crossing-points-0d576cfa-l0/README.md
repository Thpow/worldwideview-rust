# Solar Demo — Civil Crossing Points

WorldWideView Rust data-source package for `arcgis.0d576cfac50d.l0`.

ArcGIS FeatureServer layer 'Civil Crossing Points' from 'Solar Demo _WFL1'. Demo map of solar farm map. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d576cfac50d4b28a88ad00cb452d54b
- Service: https://services9.arcgis.com/eM2VFchGNirwcqj6/arcgis/rest/services/Solar_Demo__WFL1/FeatureServer
- Layer: `Civil Crossing Points` (`esriGeometryPoint`)
- Owner: `grey.johnson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
