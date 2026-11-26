# Cattle Pastures — Polygon layer

WorldWideView Rust data-source package for `arcgis.bd69f685ecb5.l0`.

ArcGIS FeatureServer layer 'Polygon layer' from 'Cattle Pastures'. Layer for inputting cattle pastures and associated data by the livestock team in Collector.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd69f685ecb5489591094db1ae583016
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/Cattle_Pastures/FeatureServer
- Layer: `Polygon layer` (`esriGeometryPolygon`)
- Owner: `elijahg@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
