# Annual Rainfall

WorldWideView Rust data-source package for `arcgis.1692cc1a5b00.l2`.

ArcGIS FeatureServer layer 'Annual_Rainfall' from 'All Rainfall Values (Monthly Data)  (1971-2020)'. UK Monthly Precipitation 1971-2020 Had-UK Grid 5k

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1692cc1a5b004de7af3d3c6f9d63e3c4
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/Annual_Rainfall_1971_2020/FeatureServer
- Layer: `Annual_Rainfall` (`esriGeometryPolygon`)
- Owner: `TeachHubUK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
