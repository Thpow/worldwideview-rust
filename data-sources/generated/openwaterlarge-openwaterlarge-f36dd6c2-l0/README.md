# Open Water Large

WorldWideView Rust data-source package for `arcgis.f36dd6c2413c.l0`.

ArcGIS FeatureServer layer 'OpenWaterLarge' from 'OpenWaterLarge'. Larger bodies of open water in Florida as compiled by the U.S. National Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f36dd6c2413c42b4b51cf322256dcb66
- Service: https://services.arcgis.com/LBbVDC0hKPAnLRpO/arcgis/rest/services/OpenWaterLarge/FeatureServer
- Layer: `OpenWaterLarge` (`esriGeometryPolygon`)
- Owner: `conservation@dcp.ufl.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
