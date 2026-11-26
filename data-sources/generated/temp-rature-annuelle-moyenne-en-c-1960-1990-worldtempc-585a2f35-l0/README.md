# Température annuelle moyenne en °C 1960-1990: WorldTempC

WorldWideView Rust data-source package for `arcgis.585a2f35bf37.l0`.

ArcGIS FeatureServer layer 'WorldTempC' from 'Température annuelle moyenne en °C 1960-1990'. Average terrestrial temperatures from Esri's Arc Atlas CD published in 1994

- ArcGIS item: https://www.arcgis.com/home/item.html?id=585a2f35bf3749cbae0ba4cf2bd56c93
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/30yrAvgTerrestrialSurfaceTemp/FeatureServer
- Layer: `WorldTempC` (`esriGeometryPolygon`)
- Owner: `depremarc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
