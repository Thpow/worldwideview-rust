# NYC_State_Assembly_Districts: NYC_State_Assembly_Districts

WorldWideView Rust data-source package for `arcgis.8fe5ce2dff1c.l0`.

ArcGIS FeatureServer layer 'NYC_State_Assembly_Districts' from 'NYC_State_Assembly_Districts'. New York State Assembly District boundaries for New York City clipped to the shoreline. These district boundaries represent the redistricting as of the US Census 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8fe5ce2dff1c4a9da3ebda46526ca837
- Service: https://services5.arcgis.com/GfwWNkhOj9bNBqoJ/arcgis/rest/services/NYC_State_Assembly_Districts/FeatureServer
- Layer: `NYC_State_Assembly_Districts` (`esriGeometryPolygon`)
- Owner: `DCP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
