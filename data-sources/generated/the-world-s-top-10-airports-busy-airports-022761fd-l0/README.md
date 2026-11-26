# The world's top 10 airports — Busy airports

WorldWideView Rust data-source package for `arcgis.022761fd4579.l0`.

ArcGIS FeatureServer layer 'Busy_airports' from 'The world's top 10 airports'. The world's top ten busiest airports (2011) by total annual passengers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=022761fd457949b2bdc31baa012d2e31
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/Busy_airports/FeatureServer
- Layer: `Busy_airports` (`esriGeometryPoint`)
- Owner: `Esri_GeoInquiry_APHG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
