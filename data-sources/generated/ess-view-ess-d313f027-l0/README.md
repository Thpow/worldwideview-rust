# ESS View — ESS

WorldWideView Rust data-source package for `arcgis.d313f027a4e1.l0`.

ArcGIS FeatureServer layer 'ESS' from 'ESS_View'. Represents any open ESS centers during an active EOC for public viewing

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d313f027a4e147c8acb01e7f83a53144
- Service: https://services.arcgis.com/U7kxTIxKEKeXs30y/arcgis/rest/services/ESS_View/FeatureServer
- Layer: `ESS` (`esriGeometryPoint`)
- Owner: `RDOS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
