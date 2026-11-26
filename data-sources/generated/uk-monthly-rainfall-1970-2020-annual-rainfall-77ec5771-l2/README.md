# Annual Rainfall (TeachHubUK)

WorldWideView Rust data-source package for `arcgis.77ec57719e1e.l2`.

ArcGIS FeatureServer layer 'Annual_Rainfall' from 'UK Monthly Rainfall (1970-2020)'. Total Monthly Precipitation 1970-2020 Had-UK Grid 5k

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77ec57719e1e42dab51cd674f9fa93ec
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/Rainfall_50yr/FeatureServer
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
