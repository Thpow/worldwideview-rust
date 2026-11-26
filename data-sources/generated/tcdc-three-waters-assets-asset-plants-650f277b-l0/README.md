# TCDC Three Waters Assets — Asset Plants

WorldWideView Rust data-source package for `arcgis.650f277b6c10.l0`.

ArcGIS FeatureServer layer 'Asset Plants' from 'TCDC Three Waters Assets'. A council-managed three waters asset service covering water supply, wastewater, stormwater, and plant records for network and site infrastructure.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=650f277b6c104100951eb49d638efa51
- Service: https://services5.arcgis.com/MYtLmLEStmKgdmln/arcgis/rest/services/TCDC_3Waters/FeatureServer
- Layer: `Asset Plants` (`esriGeometryPoint`)
- Owner: `geospatial_tcdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
