# S Station Bounds — StationWEB

WorldWideView Rust data-source package for `arcgis.5841678b128f.l0`.

ArcGIS FeatureServer layer 'StationWEB' from 'S Station Bounds'. Boundary of the Texas A&M AgriLife Research Station at Sonora

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5841678b128f48558136b5e04c8b1c9e
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/SonoraP_Bounds/FeatureServer
- Layer: `StationWEB` (`esriGeometryPolygon`)
- Owner: `matthew.crawford`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
