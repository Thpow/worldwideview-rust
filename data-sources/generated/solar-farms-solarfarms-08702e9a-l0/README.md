# Solar Farms (MFelts)

WorldWideView Rust data-source package for `arcgis.08702e9a36ce.l0`.

ArcGIS FeatureServer layer 'SolarFarms' from 'Solar Farms'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08702e9a36ce4a839fc47cc725c67a36
- Service: https://services5.arcgis.com/0a7Iq1YCMMAuR5pb/arcgis/rest/services/SolarFarms/FeatureServer
- Layer: `SolarFarms` (`esriGeometryPolygon`)
- Owner: `MFelts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
