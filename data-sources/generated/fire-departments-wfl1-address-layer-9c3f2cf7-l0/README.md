# Fire Departments — Address layer

WorldWideView Rust data-source package for `arcgis.9c3f2cf71cb1.l0`.

ArcGIS FeatureServer layer 'Address_layer' from 'Fire Departments_WFL1'. Web Map for Barry County, MO fire departments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c3f2cf71cb14ef4bb01a33073aa585b
- Service: https://services3.arcgis.com/7oDlH702gT11538g/arcgis/rest/services/Fire_Departments_WFL1/FeatureServer
- Layer: `Address_layer` (`esriGeometryPoint`)
- Owner: `BarryCoE911GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
