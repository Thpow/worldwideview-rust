# Disaster Response - Active Hurricanes, Cyclones and Typhoons — Forecast Position

WorldWideView Rust data-source package for `arcgis.19d3a0c8a51b.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Disaster Response - Active Hurricanes, Cyclones and Typhoons'. This layer displays the observed path, forecast track, and intensity of tropical cyclone activity (hurricanes, typhoons, cyclones) from the National Hurricane Center (NHC) and Joint Typhoon Warning Center (JTWC) and is part of Esri's Disaster Response Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19d3a0c8a51b44179fbf7b3a7489cb65
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
