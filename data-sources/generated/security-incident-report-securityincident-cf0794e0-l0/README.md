# Security Incident Report — Security Incident

WorldWideView Rust data-source package for `arcgis.cf0794e09dee.l0`.

ArcGIS FeatureServer layer 'SecurityIncident' from 'Security Incident Report'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf0794e09dee46af8b66061e834dc0f6
- Service: https://services9.arcgis.com/Yu2UzT0Yprgwp7dx/arcgis/rest/services/service_2838756ad96c41f2b7ac71b1bc6ecb9e/FeatureServer
- Layer: `SecurityIncident` (`esriGeometryPoint`)
- Owner: `sensingpw`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
