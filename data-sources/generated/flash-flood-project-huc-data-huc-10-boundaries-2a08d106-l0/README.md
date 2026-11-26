# Flash Flood Project - HUC Data — HUC-10 Boundaries

WorldWideView Rust data-source package for `arcgis.2a08d10629b8.l0`.

ArcGIS FeatureServer layer 'HUC-10 Boundaries' from 'Flash Flood Project - HUC Data'. A summary of variables used for calculating flash flood risk at the USGS HUC-8 and HUC-10 watershed levels. The original HUC data was obtained from the USGS NHDPlusHR Datasets for the Great Basin (HUC 16), Upper (HUC 14), and Lower Colorado River (HUC 15) Basins.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a08d10629b8477d9c5dd5926cb10bd9
- Service: https://services1.arcgis.com/2exN3kG1f2h7coIQ/arcgis/rest/services/Flash_Flood_Project_-_HUC_Data/FeatureServer
- Layer: `HUC-10 Boundaries` (`esriGeometryPolygon`)
- Owner: `u1427237@utah.edu_UofU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
