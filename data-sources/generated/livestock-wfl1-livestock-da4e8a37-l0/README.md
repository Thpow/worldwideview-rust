# livestock (cgarzon CSI)

WorldWideView Rust data-source package for `arcgis.da4e8a3741fe.l0`.

ArcGIS FeatureServer layer 'livestock' from 'livestock_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da4e8a3741fe4ddd8a639c72ec319ae5
- Service: https://services.arcgis.com/P8Cok4qAP1sTVE59/arcgis/rest/services/livestock_WFL1/FeatureServer
- Layer: `livestock` (`esriGeometryPolygon`)
- Owner: `cgarzon_CSI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
