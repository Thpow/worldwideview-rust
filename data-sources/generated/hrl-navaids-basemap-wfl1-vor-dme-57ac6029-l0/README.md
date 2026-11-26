# HRL NAVAIDs Basemap — VOR DME

WorldWideView Rust data-source package for `arcgis.57ac602907ca.l0`.

ArcGIS FeatureServer layer 'VOR_DME' from 'HRL NAVAIDs Basemap_WFL1'. NAVAIDs_Basemap

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57ac602907ca48a78800fa19fca958c1
- Service: https://services2.arcgis.com/2gKap7KMz7fy1U4a/arcgis/rest/services/NAVAIDs_Basemap_WFL1/FeatureServer
- Layer: `VOR_DME` (`esriGeometryPolygon`)
- Owner: `shannon.record_meadhunt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
