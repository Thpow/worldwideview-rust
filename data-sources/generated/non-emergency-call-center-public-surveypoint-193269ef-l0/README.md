# Non Emergency Call Center Public — surveyPoint

WorldWideView Rust data-source package for `arcgis.193269ef0e27.l0`.

ArcGIS FeatureServer layer 'surveyPoint' from 'Non Emergency Call Center Public'. This will contain all of the non emergency call center reports for the public to view.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=193269ef0e2749469345bab0242b8e26
- Service: https://services.arcgis.com/v400IkDOw1ad7Yad/arcgis/rest/services/Non_Emergency_Call_Center_Public/FeatureServer
- Layer: `surveyPoint` (`esriGeometryPoint`)
- Owner: `RaleighGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
