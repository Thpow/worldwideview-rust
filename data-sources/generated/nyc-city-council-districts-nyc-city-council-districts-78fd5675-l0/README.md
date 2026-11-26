# NYC_City_Council_Districts: NYC_City_Council_Districts

WorldWideView Rust data-source package for `arcgis.78fd5675d54e.l0`.

ArcGIS FeatureServer layer 'NYC_City_Council_Districts' from 'NYC_City_Council_Districts'. The City Council District boundaries for New York City clipped to the shoreline. The City Council redistricting process takes place every ten years to reflect population changes reported in the US Census by the New York City Council Redistricting Commission. These district boundaries represent the redistricting as of the US Census 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78fd5675d54e4f8b8d1cf921f1cef327
- Service: https://services5.arcgis.com/GfwWNkhOj9bNBqoJ/arcgis/rest/services/NYC_City_Council_Districts/FeatureServer
- Layer: `NYC_City_Council_Districts` (`esriGeometryPolygon`)
- Owner: `DCP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
