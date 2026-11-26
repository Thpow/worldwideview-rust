# Underground Utilities — Energy Facilities

WorldWideView Rust data-source package for `arcgis.66114bbab78d.l1`.

ArcGIS FeatureServer layer 'Energy Facilities' from 'Underground Utilities_WFL1'. This is a reference map for the following departments: Parks, Public Works, Water and Wastewater Facility, and Engineering.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66114bbab78d476187df9df6d08b827f
- Service: https://services2.arcgis.com/XdvFhNXsIDAT0k15/arcgis/rest/services/Underground_Utilities_WFL1/FeatureServer
- Layer: `Energy Facilities` (`esriGeometryPoint`)
- Owner: `DraytonValleyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
