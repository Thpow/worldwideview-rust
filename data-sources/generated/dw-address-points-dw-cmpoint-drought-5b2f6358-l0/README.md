# DW Address Points — DW CMpoint Drought

WorldWideView Rust data-source package for `arcgis.5b2f63589487.l0`.

ArcGIS FeatureServer layer 'DW_CMpoint_DROUGHT' from 'DW Address Points'. Public-facing address point layer derived from parcel centroids, used to support address snapping in the Report Water Waste Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b2f635894874c2c8849b60e97fa430b
- Service: https://services.arcgis.com/czCXlxn6hYtK4vdg/arcgis/rest/services/DW_AddressPoints/FeatureServer
- Layer: `DW_CMpoint_DROUGHT` (`esriGeometryPoint`)
- Owner: `jjorda@denverwater.org_DW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
