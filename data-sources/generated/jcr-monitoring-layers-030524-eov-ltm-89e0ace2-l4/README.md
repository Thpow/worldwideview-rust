# JCR Monitoring Layers 030524 — EOV LTM

WorldWideView Rust data-source package for `arcgis.89e0ace2c550.l4`.

ArcGIS FeatureServer layer 'EOV LTM' from 'JCR Monitoring Layers 030524'. Monitoring Layers uploaded to AGOL on 03052024. These include: EOV LTM, Access Issues, Photo Points, Soil Moisture Sensors

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89e0ace2c550496caf24be7f64e903e0
- Service: https://services9.arcgis.com/5eFEEcbxUCWSiJSI/arcgis/rest/services/JCR_Monitoring_Layers_030524/FeatureServer
- Layer: `EOV LTM` (`esriGeometryPoint`)
- Owner: `GIS_Manager1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
