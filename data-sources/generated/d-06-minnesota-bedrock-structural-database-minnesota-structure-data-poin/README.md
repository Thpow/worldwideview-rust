# D-06, Minnesota Bedrock Structural Database — Minnesota Structure data points

WorldWideView Rust data-source package for `arcgis.69b3b2d5156b.l0`.

ArcGIS FeatureServer layer 'Minnesota Structure data points' from 'D-06, Minnesota Bedrock Structural Database'. Comprehensive geospatial dataset of Minnesota's bedrock structural geology, including measurements and cartographic symbols for bedding, cleavage, foliation, and lineation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69b3b2d5156b4188a605bd58072cc9bb
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/D_06__Structure_Database/FeatureServer
- Layer: `Minnesota Structure data points` (`esriGeometryPoint`)
- Owner: `mgsgis_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
