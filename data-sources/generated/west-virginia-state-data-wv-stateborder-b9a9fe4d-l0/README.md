# West Virginia State Data — WV stateborder

WorldWideView Rust data-source package for `arcgis.b9a9fe4d637d.l0`.

ArcGIS FeatureServer layer 'WV_stateborder' from 'West_Virginia_State_Data'. This is a general map of the state of West Virginia featuring state border, county, HUC 8, HUC 12, shale play, and sedimentary basin layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b9a9fe4d637d4199919146afde170f62
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/West_Virginia_State_Data/FeatureServer
- Layer: `WV_stateborder` (`esriGeometryPolygon`)
- Owner: `intern_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
