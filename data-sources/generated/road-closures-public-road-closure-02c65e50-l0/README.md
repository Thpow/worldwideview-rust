# Road Closures public — Road Closure

WorldWideView Rust data-source package for `arcgis.02c65e507b44.l0`.

ArcGIS FeatureServer layer 'Road_Closure' from 'Road_Closures_public'. Locations of roads within unincorporated Monterey County, CA that are closed, according to Monterey County RMA-Public Works.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02c65e507b444818b675a881ad78f54c
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Road_Closures_public/FeatureServer
- Layer: `Road_Closure` (`esriGeometryPoint`)
- Owner: `JackieEstrada6`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
