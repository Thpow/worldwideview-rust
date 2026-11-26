# Geology of North America

WorldWideView Rust data-source package for `arcgis.55c99b91a21b.l0`.

ArcGIS FeatureServer layer 'Geology of North America' from 'Geology of North America'. This layer displays the geology of North America, Central America, and portions of the Pacific and Atlantic Oceans, symbolized by geologic age (from USGS Survey Data Series, 2005)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55c99b91a21b479e991cd486a5adeb4b
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Geology_of_North_America/FeatureServer
- Layer: `Geology of North America` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
