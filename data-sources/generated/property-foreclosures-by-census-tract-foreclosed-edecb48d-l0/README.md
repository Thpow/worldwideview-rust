# Property Foreclosures by Census Tract — Foreclosed

WorldWideView Rust data-source package for `arcgis.edecb48da938.l0`.

ArcGIS FeatureServer layer 'Foreclosed' from 'Property Foreclosures by Census Tract'. Displacement risk indicator showing the number of property transactions recorded by the King County Assessor as foreclosures.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=edecb48da9384a9c92d5d40a42f44e10
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Foreclosed/FeatureServer
- Layer: `Foreclosed` (`esriGeometryPolygon`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
