# Florida Counties — fl counties

WorldWideView Rust data-source package for `arcgis.7dfafae75869.l0`.

ArcGIS FeatureServer layer 'fl_counties' from 'Florida_Counties'. These data were developed to show the 67 counties in the State of Florida and each county's latest population estimates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7dfafae7586945b291ac9ddc3dbdda95
- Service: https://services1.arcgis.com/HpJC1O7FLVQlHgaG/arcgis/rest/services/Florida_Counties/FeatureServer
- Layer: `fl_counties` (`esriGeometryPolygon`)
- Owner: `lmsgispro`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
