# California Wildfire Perimeters and Incident Points — California Fir Feature To Poin

WorldWideView Rust data-source package for `arcgis.b849d83ab571.l2`.

ArcGIS FeatureServer layer 'California_Fir_FeatureToPoin' from 'California Wildfire Perimeters and Incident Points'. Detailed data on wildfire perimeters and incident points for California, covering fires from 1878 to present, maintained by multiple fire agencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b849d83ab5714db5be68d7f23e105ad3
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/Fire_Perimeters/FeatureServer
- Layer: `California_Fir_FeatureToPoin` (`esriGeometryPoint`)
- Owner: `bogren_MariposaCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
