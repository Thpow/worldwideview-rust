# TX Counties Lockdown Status — County Shelter-in-Place Status

WorldWideView Rust data-source package for `arcgis.bc687e31fbef.l0`.

ArcGIS FeatureServer layer 'County Shelter-in-Place Status' from 'TX_Counties_Lockdown_Status'. Status of Texas counties during COVID-19 outbreak.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc687e31fbef41b4bbb719cdd3878c3f
- Service: https://services.arcgis.com/8vL8ZFWfQxhb4uIP/arcgis/rest/services/TX_Counties_Lockdown_Status/FeatureServer
- Layer: `County Shelter-in-Place Status` (`esriGeometryPolygon`)
- Owner: `cara.wade@g.austincc.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
