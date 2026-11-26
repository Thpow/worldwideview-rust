# Emergency Phones

WorldWideView Rust data-source package for `arcgis.1b31254d0fdb.l0`.

ArcGIS FeatureServer layer 'EmergencyPhones' from 'Emergency Phones'. Emergency Call Boxes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b31254d0fdb4247a554049c935bff3e
- Service: https://services8.arcgis.com/r9beY2M9iDqCvoBt/arcgis/rest/services/Emergency_Phones/FeatureServer
- Layer: `EmergencyPhones` (`esriGeometryPoint`)
- Owner: `sonya.wilson_nvstate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
