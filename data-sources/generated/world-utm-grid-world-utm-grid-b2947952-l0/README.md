# World UTM Grid: World_UTM_Grid

WorldWideView Rust data-source package for `arcgis.b294795270aa.l0`.

ArcGIS FeatureServer layer 'World_UTM_Grid' from 'World UTM Grid'. This layer presents the Universal Transverse Mercator (UTM) zones of the world. The layer symbolizes the 6-degree wide zones employed for UTM projection.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b294795270aa4fb3bd25286bf09edc51
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_UTM_Grid/FeatureServer
- Layer: `World_UTM_Grid` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
