# Projects Upload Data Load View — Projects Upload

WorldWideView Rust data-source package for `arcgis.d029aa302f5c.l0`.

ArcGIS FeatureServer layer 'Projects_Upload' from 'Projects_Upload Data Load View'. Points layer showing Data Load projects in the AESO monthly Connection Project List. For the purposes of the AESO Congestion Portal, this layer shows only those projects included in Phase 1 of the AESO's Large Load integration program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d029aa302f5c41eba33d00ceb70b7561
- Service: https://services5.arcgis.com/6czaFAhUmpKiwuMe/arcgis/rest/services/Projects_Upload_Data_Load_View/FeatureServer
- Layer: `Projects_Upload` (`esriGeometryPoint`)
- Owner: `cthomas.aeso`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
