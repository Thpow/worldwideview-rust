# US Counties and States Agricultural Census (USDA) — US States Agriculture Census (USDA)

WorldWideView Rust data-source package for `arcgis.5cef506b3d16.l0`.

ArcGIS FeatureServer layer 'US States Agriculture Census (USDA)' from 'US Counties and States Agricultural Census (USDA)'. This dataset provides agricultural census metrics for states and counties from the 2017 Census of Agriculture. All data reflects the 2017 census with the exception of Conservation Reserve Program values indicated with '2022' in their field names.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cef506b3d164e54a6952154416c592f
- Service: https://services.arcgis.com/U7I2hMhPtOeGx0fs/arcgis/rest/services/Agricultural_Census_USDA/FeatureServer
- Layer: `US States Agriculture Census (USDA)` (`esriGeometryPolygon`)
- Owner: `atlas_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
