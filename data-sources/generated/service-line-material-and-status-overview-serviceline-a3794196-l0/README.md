# Service Line Material and Status Overview — ServiceLine

WorldWideView Rust data-source package for `arcgis.a37941960750.l0`.

ArcGIS FeatureServer layer 'ServiceLine' from 'Service Line Material and Status Overview'. Comprehensive service line data detailing material types, installation, verification, and replacement status for utility and customer-owned infrastructure.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a37941960750403b8ac480d9d7b55a2a
- Service: https://services7.arcgis.com/ovShRX1QWLiEg5eF/arcgis/rest/services/ServiceLine_viewing_01dfd3accf5c46ff8cad480aad3cd8aa/FeatureServer
- Layer: `ServiceLine` (`esriGeometryPoint`)
- Owner: `thomasyork`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
