# Terra Gen PUC Progress Tracking Map — Substations

WorldWideView Rust data-source package for `arcgis.99a25ab2bdb7.l6`.

ArcGIS FeatureServer layer 'Substations' from 'Terra Gen PUC Progress Tracking Map_WFL1'. This map will track the status of Terra Gen lines from CNC Filing to Line Energization as well as landowner intervention and protesting.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99a25ab2bdb7498a997f126ab006a726
- Service: https://services9.arcgis.com/eM2VFchGNirwcqj6/arcgis/rest/services/Terra_Gen_PUC_Progress_Tracking_Map_WFL1/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `grey.johnson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
