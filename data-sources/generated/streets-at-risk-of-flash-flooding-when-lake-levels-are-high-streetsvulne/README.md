# Streets at risk of flash flooding when lake levels are high — Streets Vulnerable To Flash

WorldWideView Rust data-source package for `arcgis.8ae77c6141df.l0`.

ArcGIS FeatureServer layer 'StreetsVulnerableToFlashFlooding_YaharaDischarge' from 'Streets at risk of flash flooding when lake levels are high'. These are streets that have portions that are below 851 feet of elevation and drain to the Yahara River. Therefore, when lake levels are high, and the Yahara River water surface is high, these streets are at higher risk to flash flooding.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ae77c6141df4494bc812d41062a15e9
- Service: https://services.arcgis.com/lx96Ahunbwmk5g5p/arcgis/rest/services/GeneralFloodRisk_gdb/FeatureServer
- Layer: `StreetsVulnerableToFlashFlooding_YaharaDischarge` (`esriGeometryPolyline`)
- Owner: `JoannaO_EN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
