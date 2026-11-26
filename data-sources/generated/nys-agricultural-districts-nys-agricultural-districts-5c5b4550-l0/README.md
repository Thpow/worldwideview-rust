# NYS Agricultural Districts

WorldWideView Rust data-source package for `arcgis.5c5b45501233.l0`.

ArcGIS FeatureServer layer 'NYS Agricultural Districts' from 'NYS Agricultural Districts'. NYS Department of Agriculture & Markets data indicating Agricultural Districts, as defined by NYS Agricultural District Law.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c5b4550123343fe95a20f0afc00f042
- Service: https://services2.arcgis.com/okXm0pb6aWH6XOGI/arcgis/rest/services/NYS_Agricultural_Districts/FeatureServer
- Layer: `NYS Agricultural Districts` (`esriGeometryPolygon`)
- Owner: `NYSDOS_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
