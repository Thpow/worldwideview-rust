# BikePGH — BikePGH Community Outreach

WorldWideView Rust data-source package for `arcgis.fad89c5556bd.l0`.

ArcGIS FeatureServer layer 'BikePGH Community Outreach' from 'BikePGH'. The master bike crash data sheet, the major data describes the time, weather, road condition, etc. when the accidents happened.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fad89c5556bd4d2d9e3cd0f161be5d45
- Service: https://services7.arcgis.com/GHzIJInXzX8PVShz/arcgis/rest/services/BikePGH/FeatureServer
- Layer: `BikePGH Community Outreach` (`esriGeometryPoint`)
- Owner: `bikepgh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
