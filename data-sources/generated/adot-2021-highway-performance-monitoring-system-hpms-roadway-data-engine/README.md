# ADOT 2021 Highway Performance Monitoring System (HPMS) Roadway Data — Engineering Station

WorldWideView Rust data-source package for `arcgis.d2afcd06d1e4.l19`.

ArcGIS FeatureServer layer 'EngineeringStation' from 'ADOT 2021 Highway Performance Monitoring System (HPMS) Roadway Data'. This is a file geodatabase containing the public facing 2021 ADOT Highway Performance Monitoring System HPMS data accepted by FHWA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d2afcd06d1e4471a86af6c775b807cf1
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/2021_ADOT_HPMS_Data/FeatureServer
- Layer: `EngineeringStation` (`esriGeometryPoint`)
- Owner: `mpdgisazgeo_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
