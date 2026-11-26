# tsu evacuation routes — Walk Time Evacuation Maps

WorldWideView Rust data-source package for `arcgis.2147323d8280.l0`.

ArcGIS FeatureServer layer 'Walk Time Evacuation Maps' from 'tsu_evacuation_routes'. The mission of the Washington Geological Survey (WGS) is to collect, develop, use, distribute, and preserve geologic information to promote the safety, health, and welfare of the citizens, protect the environment, and support the economy of Washington. In order to do this, WGS works with the National Oceanic and Atmospheric Administration (NOAA) an

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2147323d82804f71a6da0989979050c9
- Service: https://services.arcgis.com/4x406oNViizbGo13/arcgis/rest/services/tsu_evacuation_routes/FeatureServer
- Layer: `Walk Time Evacuation Maps` (`esriGeometryPolygon`)
- Owner: `OpenData_WGS_wadnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
