# USA Current Wildfires - California — Current Incidents

WorldWideView Rust data-source package for `arcgis.5adf4fafcfdd.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires - California'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information. USA Wildfires fed from IRWIN, perimeters from NIFC, registered copy of their public layer that shows only fires with a fire origin inside California, and are less than 100% contained.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5adf4fafcfdd4cb28a0510f6d9fab122
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
