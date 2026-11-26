# Renewable Energy Capacity by Feeder — Service Point

WorldWideView Rust data-source package for `arcgis.7dd015e386e4.l4`.

ArcGIS FeatureServer layer 'Service_Point' from 'Renewable Energy Capacity by Feeder_WFL1'. This map shows the renewable energy capacity of each feeder by Installed, Installed + Licensed and Installed + Licensed + CIA Approved

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7dd015e386e44cc5a7b0c922a32df2a3
- Service: https://services3.arcgis.com/yQugImuTh9vwYZJl/arcgis/rest/services/Renewable_Energy_Capacity_by_Feeder_WFL1/FeatureServer
- Layer: `Service_Point` (`esriGeometryPoint`)
- Owner: `Asset_Mgt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
