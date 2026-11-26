# Police Location Data — Police Stations

WorldWideView Rust data-source package for `arcgis.c2456af407be.l0`.

ArcGIS FeatureServer layer 'Police_Stations' from 'Police_Location_Data'. Police Precincts and Police Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2456af407be444982fd7e5df7d2b4ea
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/Police_Location_Data/FeatureServer
- Layer: `Police_Stations` (`esriGeometryPoint`)
- Owner: `StrategicAnalysis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
