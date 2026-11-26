# USA Current Wildfires — Current Incidents (Dcsbgi)

WorldWideView Rust data-source package for `arcgis.3aa24c2b0b6e.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3aa24c2b0b6e49ecb12b3a3d09ff120b
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `DCSBGI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
