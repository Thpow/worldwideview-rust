# USA Current Wildfires - Current Perimeters - October 5th 2021 — Current Incidents

WorldWideView Rust data-source package for `arcgis.b2ed6f21522e.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires - Current_Perimeters - copy October 5th 2021'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2ed6f21522e4afc8c9f5759e5a31cc2
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `jasonjgr_USCSSI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
