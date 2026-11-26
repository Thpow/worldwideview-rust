# PRT Fixed Guideway Stations: prt_fixed_guideway_stations

WorldWideView Rust data-source package for `arcgis.ed1cda3a785b.l0`.

ArcGIS FeatureServer layer 'prt_fixed_guideway_stations' from 'PRT Fixed Guideway Stations'. Pittsburgh Regional Transit fixed guideway stations by mode and type.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed1cda3a785b49cb9189642601803a01
- Service: https://services3.arcgis.com/544gNI3xxlFIWuTc/arcgis/rest/services/Fixed_Guideway_Stations/FeatureServer
- Layer: `prt_fixed_guideway_stations` (`esriGeometryPoint`)
- Owner: `gisadmin_PRT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
