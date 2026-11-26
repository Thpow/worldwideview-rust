# Wastewater — CleanOut

WorldWideView Rust data-source package for `arcgis.75229915f1d4.l1`.

ArcGIS FeatureServer layer 'CleanOut' from 'Wastewater'. The Wastewater feature server is an AGOL service dedicated to storing data used by Cityworks and edited using Waterwater.mxd

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75229915f1d443bab0732123edb48207
- Service: https://services7.arcgis.com/HZJeRdkWfUYMPJ0A/arcgis/rest/services/Wastewater/FeatureServer
- Layer: `CleanOut` (`esriGeometryPoint`)
- Owner: `GIS_Admin_TI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
