# El Dorado County Historic Fire Polygons

WorldWideView Rust data-source package for `arcgis.49a33497befa.l0`.

ArcGIS FeatureServer layer 'ElDoradoCountyHistoricFirePolygons' from 'ElDoradoCountyHistoricFirePolygons'. Provides a reasonable view of the spatial distribution of past large fires but is in no way complete. Due to missing perimeters (please see Use Limitations) this data should be used carefully for statistical analysis and reporting. Please contact the California Department of Forestry and Fire Protection’s Fire and Resource Assessment Program for a 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49a33497befa4dc883f356cbb88c8a07
- Service: https://services.arcgis.com/UHg8l1wC48WQyDSO/arcgis/rest/services/ElDoradoCountyHistoricFirePolygons/FeatureServer
- Layer: `ElDoradoCountyHistoricFirePolygons` (`esriGeometryPolygon`)
- Owner: `edcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
