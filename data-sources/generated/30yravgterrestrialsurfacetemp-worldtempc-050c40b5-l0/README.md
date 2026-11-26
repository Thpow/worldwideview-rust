# 30yr Avg Terrestrial Surface Temp — WorldTempC

WorldWideView Rust data-source package for `arcgis.050c40b50c19.l0`.

ArcGIS FeatureServer layer 'WorldTempC' from '30yrAvgTerrestrialSurfaceTemp'. Average terrestrial temperatures from Esri's Arc Atlas CD published in 1994

- ArcGIS item: https://www.arcgis.com/home/item.html?id=050c40b50c1943e9bbbc8c7e50ebe96e
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/30yrAvgTerrestrialSurfaceTemp/FeatureServer
- Layer: `WorldTempC` (`esriGeometryPolygon`)
- Owner: `Esri_TESS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
