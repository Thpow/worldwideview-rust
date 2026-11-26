# IV1 Transportation — Traffic Counts

WorldWideView Rust data-source package for `arcgis.c0ca7e99ecf6.l0`.

ArcGIS FeatureServer layer 'Traffic Counts' from 'IV1_Transportation'. Web layer containing transportation related data for Hall County/Grand Island

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0ca7e99ecf64f1c9bc530049d462f9c
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/IV1_Transportation/FeatureServer
- Layer: `Traffic Counts` (`esriGeometryPolyline`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
