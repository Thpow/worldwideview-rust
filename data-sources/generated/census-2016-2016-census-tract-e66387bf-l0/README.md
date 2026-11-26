# Census 2016 — 2016 Census Tract

WorldWideView Rust data-source package for `arcgis.e66387bfc43e.l0`.

ArcGIS FeatureServer layer '2016 Census Tract' from 'Census 2016'. Statistics Canada Census Data from 2016. This dataset includes all tables provided by Statistics Canada joined with the census tracts. Each topic covered by the census is featured as a separate table in this dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e66387bfc43e4430903f07daf5c640dc
- Service: https://services3.arcgis.com/rl7ACuZkiFsmDA2g/arcgis/rest/services/Census2016/FeatureServer
- Layer: `2016 Census Tract` (`esriGeometryPolygon`)
- Owner: `BramptonMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
