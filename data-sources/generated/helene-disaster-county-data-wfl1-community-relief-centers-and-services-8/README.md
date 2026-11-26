# Helene Disaster County Data — Community relief centers and services

WorldWideView Rust data-source package for `arcgis.8aa4a6d62657.l2`.

ArcGIS FeatureServer layer 'Community relief centers and services' from 'Helene Disaster County Data_WFL1'. Data for recovery use following Hurricane Helene in declared disaster counties. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8aa4a6d6265740ea8375d2b4927a2bb5
- Service: https://services1.arcgis.com/KUeKSLlMUcWvuPRM/arcgis/rest/services/Helene_Disaster_County_Data_WFL1/FeatureServer
- Layer: `Community relief centers and services` (`esriGeometryPoint`)
- Owner: `drewry.k_ENVR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
