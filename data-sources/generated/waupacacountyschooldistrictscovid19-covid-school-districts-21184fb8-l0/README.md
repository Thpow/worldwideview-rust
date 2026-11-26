# Waupaca County School Districts Covid19 — covid school districts

WorldWideView Rust data-source package for `arcgis.21184fb8c2d1.l0`.

ArcGIS FeatureServer layer 'covid_school_districts' from 'WaupacaCountySchoolDistrictsCovid19'. Total and active covid-19 cases by school district in Waupaca County. Updated weekly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21184fb8c2d149549756793c38e2e1ac
- Service: https://services3.arcgis.com/7eEEBGPmOQcC1gAa/arcgis/rest/services/WaupacaCountySchoolDistrictsCovid19/FeatureServer
- Layer: `covid_school_districts` (`esriGeometryPolygon`)
- Owner: `WaupacaCounty_LIO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
