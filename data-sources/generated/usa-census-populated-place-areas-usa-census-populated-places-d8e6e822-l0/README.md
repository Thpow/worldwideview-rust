# USA Census Populated Place Areas — USA Census Populated Places

WorldWideView Rust data-source package for `arcgis.d8e6e822e6b4.l0`.

ArcGIS FeatureServer layer 'USA_Census_Populated_Places' from 'USA Census Populated Place Areas'. U.S. Census Populated Place Areas provides the boundaries and 2020 U.S. Census class, codes, and population information for the Census populated places of the United States. Populated Place Areas are polygons containing population totals from the 2020 Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8e6e822e6b44d80b4d3b5fe7538576d
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_Populated_Places/FeatureServer
- Layer: `USA_Census_Populated_Places` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
