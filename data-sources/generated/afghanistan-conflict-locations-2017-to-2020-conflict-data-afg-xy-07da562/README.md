# conflict data afg XY

WorldWideView Rust data-source package for `arcgis.07da562f1eb3.l0`.

ArcGIS FeatureServer layer 'conflict_data_afg_XY' from 'Afghanistan Conflict Locations 2017 to 2020'. Locations of reported conflict in Afghanistan from 2020 to 2017. Locations only, does not include details of conflict type. Conflict locations derived from publicly available ACLED data downloaded from Humanitarian Data Exchange.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07da562f1eb34261868286ea85aaf8a9
- Service: https://services5.arcgis.com/FKwcDz27wRAj4HUT/arcgis/rest/services/Afghanistan_Conflict_Locations_2017_to_2020/FeatureServer
- Layer: `conflict_data_afg_XY` (`esriGeometryPoint`)
- Owner: `ahostetler_clarku`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
