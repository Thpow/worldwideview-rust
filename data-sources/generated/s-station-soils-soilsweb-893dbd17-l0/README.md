# S Station Soils — SoilsWEB

WorldWideView Rust data-source package for `arcgis.893dbd17cf09.l0`.

ArcGIS FeatureServer layer 'SoilsWEB' from 'S Station Soils'. Refined Soil Data of the Texas A&M AgriLife Research Station at Sonora

- ArcGIS item: https://www.arcgis.com/home/item.html?id=893dbd17cf094aa1a10e6c61e8ada6d3
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/SonoraP_Soils/FeatureServer
- Layer: `SoilsWEB` (`esriGeometryPolygon`)
- Owner: `matthew.crawford`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
