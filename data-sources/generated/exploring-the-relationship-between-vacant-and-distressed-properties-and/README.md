# Exploring the Relationship Between Vacant and Distressed Properties and Community Health and

WorldWideView Rust data-source package for `arcgis.f9030ba6ae50.l3`.

ArcGIS FeatureServer layer 'Crime_201506_201510' from 'Exploring the Relationship Between Vacant and Distressed Properties and Community Health and Safety- Layer Package'. This map layer package contains data from the Thriving Communities Institute's 2015 Cleveland property survey, crime incident data from the Cleveland Police Department, and elevated blood lead level tests from the Ohio Department of Health. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9030ba6ae5042ee9b65abcf548bf72d
- Service: https://services3.arcgis.com/8a4lrasHsYiB0dvX/arcgis/rest/services/VacancyPrediction_20170206_au/FeatureServer
- Layer: `Crime_201506_201510` (`esriGeometryPoint`)
- Owner: `aprilhirsh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
