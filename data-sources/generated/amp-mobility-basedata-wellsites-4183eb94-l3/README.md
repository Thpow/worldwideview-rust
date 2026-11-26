# AMP Mobility Basedata — Wellsites

WorldWideView Rust data-source package for `arcgis.4183eb946ab6.l3`.

ArcGIS FeatureServer layer 'WELLSITES' from 'AMP_Mobility_Basedata'. This application maps AltaLink's assets with some basedata that is published on the GIS Portal for employees with a corporate iPhone. This application allows a user to access the maps 24/7 which is searchable based on asset information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4183eb946ab646eb8002bc4359db9535
- Service: https://services5.arcgis.com/inMLldXC6rl9hzDo/arcgis/rest/services/AMP_Mobility_Basedata/FeatureServer
- Layer: `WELLSITES` (`esriGeometryPoint`)
- Owner: `agol_prod_config`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
