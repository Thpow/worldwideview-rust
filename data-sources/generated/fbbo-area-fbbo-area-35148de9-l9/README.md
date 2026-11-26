# FBBO Area

WorldWideView Rust data-source package for `arcgis.35148de94938.l9`.

ArcGIS FeatureServer layer 'FBBO_Area' from 'FBBO Area'. Boundary of the Forman's Branch Bird Observatory at Washington College's River and Field Campus.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35148de94938451b90f00f35f06320d5
- Service: https://services2.arcgis.com/utBig56dGaw25bwu/arcgis/rest/services/FBBO_Area/FeatureServer
- Layer: `FBBO_Area` (`esriGeometryPolygon`)
- Owner: `CES_Master`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
