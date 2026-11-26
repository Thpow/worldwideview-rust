# General Info — Historical Lots

WorldWideView Rust data-source package for `arcgis.57d69f8b2d25.l2`.

ArcGIS FeatureServer layer 'Historical Lots' from 'General_Info'. This is the General Info Feature Service used for REACH

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57d69f8b2d2549bab2ac76b790e7b3af
- Service: https://services5.arcgis.com/zh4IrtLvSvA0sfub/arcgis/rest/services/General_Info/FeatureServer
- Layer: `Historical Lots` (`esriGeometryPolyline`)
- Owner: `nharris_mcpa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
