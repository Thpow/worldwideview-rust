# County — Iowa Counties

WorldWideView Rust data-source package for `arcgis.a29d66123f10.l0`.

ArcGIS FeatureServer layer 'Iowa Counties' from 'County'. The feature class contains the current county borders for the State of Iowa. These boundaries have been cartographically enhanced to reflect the major changes along the Missouri and Mississippi Rivers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a29d66123f1046e8acefeff2ee121fa3
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/County_View/FeatureServer
- Layer: `Iowa Counties` (`esriGeometryPolygon`)
- Owner: `IowaDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
