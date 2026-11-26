# Cell Towers — Cell Tower (DataMVI Groveland)

WorldWideView Rust data-source package for `arcgis.dcd43112b027.l1`.

ArcGIS FeatureServer layer 'Cell Tower' from 'Cell Towers'. Serve as base information for use in GIS systems for general planning, analytical, and research purposes. It is not intended for engineering work or to legally define reservation boundaries, FCC licensee data or FCC market boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcd43112b02748bdbbe8935a36198bec
- Service: https://services.arcgis.com/xEgvNONu6FbcEW52/arcgis/rest/services/Cell_Towers/FeatureServer
- Layer: `Cell Tower` (`esriGeometryPoint`)
- Owner: `DataMVI_Groveland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
