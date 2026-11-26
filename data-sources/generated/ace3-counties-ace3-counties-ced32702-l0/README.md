# ACE3 Counties

WorldWideView Rust data-source package for `arcgis.ced3270264ee.l0`.

ArcGIS FeatureServer layer 'ACE3_Counties' from 'ACE3 Counties'. 3,222 counties (Census cartographic boundary 2024, 1:500k): Black population, computer and broadband access, insurance, tech jobs (QWI), data center counts, Black faith institutions. Held fields kept.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ced3270264ee4a74b4aa77fbd1aa2496
- Service: https://services6.arcgis.com/9O7yF3x7n4LERdqP/arcgis/rest/services/ACE3_Counties/FeatureServer
- Layer: `ACE3_Counties` (`esriGeometryPolygon`)
- Owner: `cjohnson_wecount`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
