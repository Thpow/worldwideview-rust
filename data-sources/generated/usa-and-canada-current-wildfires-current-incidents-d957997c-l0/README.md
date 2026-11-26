# USA and Canada Current Wildfires — Current Incidents

WorldWideView Rust data-source package for `arcgis.d957997ccee7.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA and Canada Current Wildfires'. These layers represent wildfires that have been updated within the past 7 days in the United States and Canada. U.S. wildfires are sourced from IRWIN and NIFC. Canadian wildfires are sourced from the Canadian Forest Service (CFS) Canadian Wildland Fire Information System (CWFIS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d957997ccee7408287a963600a77f61f
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
