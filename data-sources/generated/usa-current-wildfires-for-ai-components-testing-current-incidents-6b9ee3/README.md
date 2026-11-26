# USA Current Wildfires (for ai-components testing) — Current Incidents

WorldWideView Rust data-source package for `arcgis.6b9ee36e2b4e.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires (for ai-components testing)'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b9ee36e2b4e482ab032e305056d4eaf
- Service: https://services.arcgis.com/V6ZHFr6zdgNZuVG0/arcgis/rest/services/USA_Current_Wildfires_(for_ai-components_testing)/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `kekenesri`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
