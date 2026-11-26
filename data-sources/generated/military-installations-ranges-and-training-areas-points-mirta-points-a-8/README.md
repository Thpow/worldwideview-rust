# Military Installations, Ranges, and Training Areas - Points — MIRTA Points A

WorldWideView Rust data-source package for `arcgis.8acd7277c2d0.l0`.

ArcGIS FeatureServer layer 'MIRTA_Points_A' from 'Military Installations, Ranges, and Training Areas - Points'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the Department of Defense, displays military installations, ranges, and training areas (MIRTA) in the United States and its territories. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8acd7277c2d04bc294c927fc7149c626
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/MIRTA_Points_A_view/FeatureServer
- Layer: `MIRTA_Points_A` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
