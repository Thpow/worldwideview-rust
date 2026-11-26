# Hazard - Tropical Cyclone - Live - Point - Western Pacific / Current Storm Position (Esri/NHC)

WorldWideView Rust data-source package for `arcgis.3b5a6cb6e6db.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Hazard - Tropical Cyclone - Live - Point - Western Pacific / Current Storm Position (Esri/NHC)'. This layer describes the observed path, forecast track, and intensity of tropical cyclone activity (hurricanes, typhoons, cyclones) from the National Hurricane Center (NHC) and Joint Typhoon Warning Center (JTWC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b5a6cb6e6db43a8b99270967a834624
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
