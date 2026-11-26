# HCFWS - Rain and Weather Stations — Harris County Flood Warning System FWD

WorldWideView Rust data-source package for `arcgis.6adaff754966.l0`.

ArcGIS FeatureServer layer 'HarrisCountyFloodWarningSystem_FWD' from 'HCFWS - Rain and Weather Stations '. Shows locations of the monitors and details of each. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6adaff75496640fe8f11e82435842752
- Service: https://services6.arcgis.com/ghs8JYGzwZM6Zl6x/arcgis/rest/services/Harris_County_Flood_Warning_System_FWD/FeatureServer
- Layer: `HarrisCountyFloodWarningSystem_FWD` (`esriGeometryPoint`)
- Owner: `FWD_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
