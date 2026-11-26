# APCo Utilities — APCo Substations

WorldWideView Rust data-source package for `arcgis.3980badf3b88.l0`.

ArcGIS FeatureServer layer 'APCo Substations' from 'APCo_Utilities'. Alabama Power Company transmission lines and substations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3980badf3b88452a9e01ca5628a1d647
- Service: https://services6.arcgis.com/VUsVQlvugJlIRS3I/arcgis/rest/services/APCo_Utilities/FeatureServer
- Layer: `APCo Substations` (`esriGeometryPoint`)
- Owner: `karen.hall@POWERSOUTH.COM_PowerSouth`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
