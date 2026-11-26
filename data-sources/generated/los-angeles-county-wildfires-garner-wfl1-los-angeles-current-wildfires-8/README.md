# Los Angeles County Wildfires Garner — Los Angeles Current wildfires

WorldWideView Rust data-source package for `arcgis.8ca674a01977.l0`.

ArcGIS FeatureServer layer 'Los_Angeles_Current_wildfires' from 'Los Angeles County Wildfires Garner_WFL1'. A map of wildfires in the USA currently impacting only Los Angeles County California. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ca674a019774beba3a0ada053442a50
- Service: https://services1.arcgis.com/4OouWsRyOft5wqPC/arcgis/rest/services/Los_Angeles_County_Wildfires_Garner_WFL1/FeatureServer
- Layer: `Los_Angeles_Current_wildfires` (`esriGeometryPoint`)
- Owner: `agarner2_UNAGeoDept`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
