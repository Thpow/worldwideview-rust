# School Performance for Navigator 2018 — School Sites Navigator2018

WorldWideView Rust data-source package for `arcgis.cb4ecaf46257.l0`.

ArcGIS FeatureServer layer 'SchoolSitesNavigator2018' from 'School Performance for Navigator 2018'. California public school locations configured specifically to support the California School Dashboard Navigator web map application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb4ecaf46257473991c43b4da121beb7
- Service: https://services3.arcgis.com/fdvHcZVgB2QSRNkL/arcgis/rest/services/SchoolSitesPerformanceColors2018DupsNew/FeatureServer
- Layer: `SchoolSitesNavigator2018` (`esriGeometryPoint`)
- Owner: `GregnCA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
