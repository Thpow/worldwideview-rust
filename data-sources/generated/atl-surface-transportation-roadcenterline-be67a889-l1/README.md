# ATL Surface Transportation — Road Centerline

WorldWideView Rust data-source package for `arcgis.be67a8899f11.l1`.

ArcGIS FeatureServer layer 'RoadCenterline' from 'ATL_Surface_Transportation'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be67a8899f114afd819e18091abf4a1a
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/ATL_Surface_Transportation/FeatureServer
- Layer: `RoadCenterline` (`esriGeometryPolyline`)
- Owner: `mbeavers_aviation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
