# Proposals Projects

WorldWideView Rust data-source package for `arcgis.30db8c7dfd8a.l0`.

ArcGIS FeatureServer layer 'ProposalsProjects' from 'ProposalsProjects'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=30db8c7dfd8a434887e3e75991ca46d4
- Service: https://services.arcgis.com/P8Cok4qAP1sTVE59/arcgis/rest/services/ProposalsProjects/FeatureServer
- Layer: `ProposalsProjects` (`esriGeometryMultipoint`)
- Owner: `D.Hassan_IITA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
