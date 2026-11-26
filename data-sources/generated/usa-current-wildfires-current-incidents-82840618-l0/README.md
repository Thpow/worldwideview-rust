# USA Current Wildfires — Current Incidents (HSACadmin)

WorldWideView Rust data-source package for `arcgis.828406184eb3.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=828406184eb3468aa149c7331b15176b
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `HSACadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
