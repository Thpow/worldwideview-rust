# Urban Precipitation and Temperature RCP 2.6 2050 — Cities Precip Temp2.6

WorldWideView Rust data-source package for `arcgis.dc4780c632e9.l0`.

ArcGIS FeatureServer layer 'Cities_Precip_Temp2.6' from 'Urban Precipitation and Temperature RCP 2.6 2050'. Feature service that combines average precipitation and temperature change predictions in 2040-2059 along with population data for major cities around the world. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc4780c632e9416cad5b496f4f50738c
- Service: https://services.arcgis.com/nGt4QxSblgDfeJn9/arcgis/rest/services/CItiesClimate26/FeatureServer
- Layer: `Cities_Precip_Temp2.6` (`esriGeometryPoint`)
- Owner: `dpisut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
