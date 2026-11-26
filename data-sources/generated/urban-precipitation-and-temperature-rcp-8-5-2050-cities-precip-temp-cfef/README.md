# Urban Precipitation and Temperature RCP 8.5 2050 — Cities Precip Temp

WorldWideView Rust data-source package for `arcgis.cfef8fc1fafc.l0`.

ArcGIS FeatureServer layer 'Cities_Precip_Temp' from 'Urban Precipitation and Temperature RCP 8.5 2050'. Feature service that combines average precipitation and temperature change predictions in 2040-2059 along with population data for major cities around the world. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cfef8fc1fafc4c47bbdba271aa16d43b
- Service: https://services.arcgis.com/nGt4QxSblgDfeJn9/arcgis/rest/services/Cities_Precip_and_Temp_RCP_85_2040/FeatureServer
- Layer: `Cities_Precip_Temp` (`esriGeometryPoint`)
- Owner: `dpisut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
