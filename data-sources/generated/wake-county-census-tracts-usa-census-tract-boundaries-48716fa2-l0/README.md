# Wake County Census Tracts — USA Census Tract Boundaries

WorldWideView Rust data-source package for `arcgis.48716fa24f5b.l0`.

ArcGIS FeatureServer layer 'USA Census Tract Boundaries' from 'Wake County Census Tracts'. This layer presents the USA 2020 Census tract boundaries of the United States in the 50 states and the District of Columbia. It includes total population and details of the county/parish and state in which each tract is located.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48716fa24f5b4f3a9eefc243bdd9e8b3
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_Tracts/FeatureServer
- Layer: `USA Census Tract Boundaries` (`esriGeometryPolygon`)
- Owner: `RaleighGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
