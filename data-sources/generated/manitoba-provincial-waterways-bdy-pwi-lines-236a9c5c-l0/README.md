# Manitoba Provincial Waterways : BDY_PWI_Lines

WorldWideView Rust data-source package for `arcgis.236a9c5c7cdc.l0`.

ArcGIS FeatureServer layer 'BDY_PWI_Lines' from 'Manitoba Provincial Waterways '. This line and polygon dataset was created to provide a record of the designated Provincial Waterways in Manitoba.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=236a9c5c7cdc43b6af93d92d4d7e3724
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Provincial_Waterways/FeatureServer
- Layer: `BDY_PWI_Lines` (`esriGeometryPolyline`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
