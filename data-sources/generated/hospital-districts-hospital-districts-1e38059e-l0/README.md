# Hospital Districts: Hospital Districts

WorldWideView Rust data-source package for `arcgis.1e38059e23ae.l0`.

ArcGIS FeatureServer layer 'Hospital Districts' from 'Hospital Districts'. Incorporated hospital district boundaries in King County maintained for election purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e38059e23ae427494be502e6a28a5e1
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/HSPDST_AREA_408/FeatureServer
- Layer: `Hospital Districts` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
