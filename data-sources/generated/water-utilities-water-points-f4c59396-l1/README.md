# Water Utilities — water points

WorldWideView Rust data-source package for `arcgis.f4c59396c32d.l1`.

ArcGIS FeatureServer layer 'water_points' from 'Water Utilities'. Chehalis Water, Sewer, and Stormwater utility point and line features. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4c59396c32d48d9a075eaedc8a92d4d
- Service: https://services6.arcgis.com/XxKAEfP5vGVXg6yk/arcgis/rest/services/Water_Utilities/FeatureServer
- Layer: `water_points` (`esriGeometryPoint`)
- Owner: `jjoyner_chehalis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
