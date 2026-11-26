# USA Census Tract Boundaries: USA Census Tract Boundaries

WorldWideView Rust data-source package for `arcgis.20f5d275113e.l0`.

ArcGIS FeatureServer layer 'USA Census Tract Boundaries' from 'USA Census Tract Boundaries'. This layer presents the 2020 U.S. Census Tract boundaries of the United States in the 50 states and the District of Columbia. It includes 2020 U.S. Census codes and population information. Tracts are polygons containing population totals from the 2020 Census and Esri Updated Demographics.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=20f5d275113e4066bf311236d9dcc3d4
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_Tracts/FeatureServer
- Layer: `USA Census Tract Boundaries` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
