# USA Current Wildfires - Current Perimeters — Current Incidents (ARC Rich.Stancliff 2210049)

WorldWideView Rust data-source package for `arcgis.ac7cff82475f.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires - Current_Perimeters'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac7cff82475f4876a6f93b7fb4e9939d
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `ARC_Rich.Stancliff_2210049`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
