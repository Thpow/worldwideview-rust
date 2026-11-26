# OHP Existing Utilities — Point 1

WorldWideView Rust data-source package for `arcgis.e46978df0ef4.l26`.

ArcGIS FeatureServer layer 'Point_1' from 'OHP_EXISTING UTILITIES'. All existing utilities in the OHP project zone

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e46978df0ef445968c4a936e89838204
- Service: https://services6.arcgis.com/MJL7ERS6nTm5gNLo/arcgis/rest/services/OHP_EXISTING_UTILITIES/FeatureServer
- Layer: `Point_1` (`esriGeometryPoint`)
- Owner: `alberto.quinones`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
