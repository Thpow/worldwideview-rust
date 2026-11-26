# GVA Census Data — Shootings

WorldWideView Rust data-source package for `arcgis.4103d9037f60.l112`.

ArcGIS FeatureServer layer 'Shootings' from 'GVA Census Data'. Selected layers from the American Community Survey 2019-2023. Contains: Families Below the Poverty Line HS Graduate or Less At Least Some College Median Household Income Median Home Value Percent Non-White Unemployment Rate Shootings

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4103d9037f6045b280b6c36ee2012265
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/GVA_Census_Updated_2_WFL1/FeatureServer
- Layer: `Shootings` (`esriGeometryPolygon`)
- Owner: `jobrienQ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
