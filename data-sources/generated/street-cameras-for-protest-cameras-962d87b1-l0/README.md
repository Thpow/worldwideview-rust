# Street Cameras for Protest — Cameras

WorldWideView Rust data-source package for `arcgis.962d87b1d487.l0`.

ArcGIS FeatureServer layer 'Cameras' from 'Street Cameras for Protest'. Street Camera layer with updated attributes to work with dashbaord video viewer widget requiring a .jpg input. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=962d87b1d4874463acab7e347ea601e5
- Service: https://services1.arcgis.com/fGahaSQSAcHXfi8G/arcgis/rest/services/Street_Cameras_Update/FeatureServer
- Layer: `Cameras` (`esriGeometryPoint`)
- Owner: `AdminModelLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
