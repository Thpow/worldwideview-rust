# USA Counties Generalized Boundaries — USA Counties - Generalized

WorldWideView Rust data-source package for `arcgis.3c164274a807.l0`.

ArcGIS FeatureServer layer 'USA Counties - Generalized' from 'USA Counties Generalized Boundaries'. This layer provides 2020 U.S. Census codes and population information, and generalized county (or county equivalent) boundaries for the United States in the 50 states and the District of Columbia. U.S. Counties Generalized are polygons containing population totals from the 2020 Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c164274a80748dda926a046525da610
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Counties_Generalized_Boundaries/FeatureServer
- Layer: `USA Counties - Generalized` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
