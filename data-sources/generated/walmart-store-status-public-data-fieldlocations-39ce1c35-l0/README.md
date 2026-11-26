# Walmart Store Status Public Data — Fieldlocations

WorldWideView Rust data-source package for `arcgis.39ce1c357bd2.l0`.

ArcGIS FeatureServer layer 'Fieldlocations' from 'Walmart Store Status Public Data'. Walmart store status from the Walmart Emergency Operations Center.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39ce1c357bd2424ca481db84aed29464
- Service: https://services1.arcgis.com/WyIdBuoLrhwRHOSA/arcgis/rest/services/STORE_STATUS_PUBLIC_VIEW/FeatureServer
- Layer: `Fieldlocations` (`esriGeometryPoint`)
- Owner: `walmart_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
