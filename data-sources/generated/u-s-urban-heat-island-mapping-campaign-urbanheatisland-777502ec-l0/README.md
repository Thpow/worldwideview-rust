# U.S. Urban Heat Island Mapping Campaign — Urban Heat Island

WorldWideView Rust data-source package for `arcgis.777502ece2b3.l0`.

ArcGIS FeatureServer layer 'UrbanHeatIsland' from 'U.S. Urban Heat Island Mapping Campaign'. NOAA Urban Heat Island campaign to map temperatures has been summarized by neighborhood and includes environmental and demographic information. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=777502ece2b343f7b3ec54170f0d972e
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/UrbanHeatIslands_v3/FeatureServer
- Layer: `UrbanHeatIsland` (`esriGeometryPolygon`)
- Owner: `esri_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
