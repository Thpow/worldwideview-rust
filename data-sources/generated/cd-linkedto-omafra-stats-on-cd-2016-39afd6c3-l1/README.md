# CD Linkedto Omafra Stats — ON CD 2016

WorldWideView Rust data-source package for `arcgis.39afd6c3297b.l1`.

ArcGIS FeatureServer layer 'ON_CD_2016' from 'CD_Linkedto_OMAFRA_Stats'. Census Division feature layer which includes in the attribute table links to OMAFRA's Ag Census summary spreadsheets. Updated to include 2021 data. https://data.ontario.ca/dataset/ontario-farm-data-by-county

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39afd6c3297b4c1b9f9a50991cb759b2
- Service: https://services1.arcgis.com/pbmLC0kii9WWwA29/arcgis/rest/services/CD_Linkedto_OMAFRA_Stats/FeatureServer
- Layer: `ON_CD_2016` (`esriGeometryPolygon`)
- Owner: `OMAFRAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
