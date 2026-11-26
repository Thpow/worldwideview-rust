# USA Current Wildfires Sheldon Leufkens — Current Incidents

WorldWideView Rust data-source package for `arcgis.27e7cdf1001b.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires Sheldon Leufkens'. 07/19/2026, This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27e7cdf1001b47da9248dee049d3e1b8
- Service: https://services1.arcgis.com/x4h61KaW16vFs7PM/arcgis/rest/services/USA_Current_Wildfires_Sheldon_Leufkens/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `leufkens_uhm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
