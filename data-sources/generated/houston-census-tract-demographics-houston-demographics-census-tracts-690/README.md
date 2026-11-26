# Houston Census Tract Demographics — Houston Demographics Census Tracts

WorldWideView Rust data-source package for `arcgis.69016c145246.l0`.

ArcGIS FeatureServer layer 'Houston_Demographics_Census_Tracts' from 'Houston Census Tract Demographics'. This layer contains selected Census Tracts in the Houston, Texas area. They contain demographic attributes from the Esri 2019 estimates and the 2013-2017 American Community Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69016c145246426bb13cd90c92b3118d
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Houston_Census_Tract_Demographics/FeatureServer
- Layer: `Houston_Demographics_Census_Tracts` (`esriGeometryPolygon`)
- Owner: `Esri_Tutorials`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
