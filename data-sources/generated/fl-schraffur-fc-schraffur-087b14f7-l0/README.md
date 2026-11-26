# fl schraffur — fc schraffur

WorldWideView Rust data-source package for `arcgis.087b14f788b8.l0`.

ArcGIS FeatureServer layer 'fc_schraffur' from 'fl_schraffur'. Ausbaupolygone mit pol_name = 'gw%'

- ArcGIS item: https://www.arcgis.com/home/item.html?id=087b14f788b842049612a9e34995a3ca
- Service: https://services-eu1.arcgis.com/UXGbl1jrb6byd1c6/arcgis/rest/services/fl_schraffur/FeatureServer
- Layer: `fc_schraffur` (`esriGeometryPolygon`)
- Owner: `jessica.palka_dgn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
