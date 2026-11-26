# Case Maps for COVID19 — Casesbypop

WorldWideView Rust data-source package for `arcgis.09e0d01d8e8e.l0`.

ArcGIS FeatureServer layer 'Casesbypop' from 'Case Maps for COVID19'. Case maps for Cases from yesterday, for the past 7 days and for the past 14 days. These data are county-level. Population data are from the U.S. Census American Community Survey (ACS) 5 YR estimates 2014-2018 accessed on 7/23/2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=09e0d01d8e8e46b6ae678c256d918178
- Service: https://services1.arcgis.com/CY1LXxl9zlJeBuRZ/arcgis/rest/services/Case_Maps_for_COVID19/FeatureServer
- Layer: `Casesbypop` (`esriGeometryPolygon`)
- Owner: `Epidemiology.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
