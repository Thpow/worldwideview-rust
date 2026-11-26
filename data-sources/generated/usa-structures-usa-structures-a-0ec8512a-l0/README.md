# USA Structures — USA Structures A

WorldWideView Rust data-source package for `arcgis.0ec8512ad21e.l0`.

ArcGIS FeatureServer layer 'USA_Structures_A' from 'USA Structures'. This feature layer, utilizing Federal Emergency Management Agency data, displays footprints for all structures (buildings) greater than 450 square feet in the United States and its territories. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ec8512ad21e4bb987d7e848d14e7e24
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/USA_Structures_View/FeatureServer
- Layer: `USA_Structures_A` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
