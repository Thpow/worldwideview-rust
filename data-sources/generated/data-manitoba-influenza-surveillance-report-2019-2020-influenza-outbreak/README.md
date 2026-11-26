# Data - Manitoba Influenza Surveillance Report 2019-2020: Influenza_Outbreak_Locations_in_Manitoba

WorldWideView Rust data-source package for `arcgis.6c7c20bafbd6.l4`.

ArcGIS FeatureServer layer 'Influenza_Outbreak_Locations_in_Manitoba' from 'Data - Manitoba Influenza Surveillance Report 2019-2020'. Seasonal influenza surveillance data are collected weekly from various sources and then summarized for reporting using figures and maps. This data are presented in the online report "Manitoba Weekly Influenza Surveillance Report 2019-2020".

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6c7c20bafbd64fb0904d2121694c6a5f
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Manitoba_Influenza_Surveillance_Report_Data_2019_2020/FeatureServer
- Layer: `Influenza_Outbreak_Locations_in_Manitoba` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
