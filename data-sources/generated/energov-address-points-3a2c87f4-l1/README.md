# Energov — Address Points

WorldWideView Rust data-source package for `arcgis.3a2c87f4aab2.l1`.

ArcGIS FeatureServer layer 'Address Points' from 'Energov'. This dynamic map service contains all data layers for use in the EnerGov mapping platform.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a2c87f4aab24cdb814eb74b684065f3
- Service: https://services1.arcgis.com/bqfNVPUK3HOnCFmA/arcgis/rest/services/Energov/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `JohnsCreekGA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
