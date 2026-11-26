# Reported Hate Crimes

WorldWideView Rust data-source package for `arcgis.716bbbf4c028.l0`.

ArcGIS FeatureServer layer 'hate_crime_2003_2020_LAC_HRC_by_tract' from 'Reported Hate Crimes'. Reported Hate Crimes between 2003-2020 provided by Los Angeles County Human Resources Commission

- ArcGIS item: https://www.arcgis.com/home/item.html?id=716bbbf4c0284a77b0863b2ef7d048cc
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Reported_Hate_Crimes/FeatureServer
- Layer: `hate_crime_2003_2020_LAC_HRC_by_tract` (`esriGeometryPolygon`)
- Owner: `SJulius@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
