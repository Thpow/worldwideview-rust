# 1950 2022 tornadopath

WorldWideView Rust data-source package for `arcgis.80d2ea076efd.l0`.

ArcGIS FeatureServer layer '1950_2022_tornadopath' from '1950_2022_tornadopath'. This is the 1950-2022 Storm Predicition Center (SPC) tracks. This is used for the 1974 Super Outbreak Dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80d2ea076efd4f408b3c1f117e7d5f37
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/1950_2022_tornadopath/FeatureServer
- Layer: `1950_2022_tornadopath` (`esriGeometryPolyline`)
- Owner: `NWS.ATL_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
