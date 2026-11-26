# Dams: Dams

WorldWideView Rust data-source package for `arcgis.2c4240090d4c.l0`.

ArcGIS FeatureServer layer 'Dams' from 'Dams'. To delineate dams within Santa Clara County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c4240090d4c4a9dbf77694c0d5456cd
- Service: https://services2.arcgis.com/9KdAx8qBsHiGXOEw/arcgis/rest/services/Dams/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `SCVWDGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
