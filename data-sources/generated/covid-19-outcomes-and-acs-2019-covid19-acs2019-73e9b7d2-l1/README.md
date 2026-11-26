# COVID-19 Outcomes and ACS (2019) — covid19 acs2019

WorldWideView Rust data-source package for `arcgis.73e9b7d205cc.l1`.

ArcGIS FeatureServer layer 'covid19_acs2019' from 'COVID-19 Outcomes and ACS (2019)'. This feature layer contains the COVID-19 outcomes and American Community Survey results of 2019 for each county throughout the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73e9b7d205cc4731a350f6b939477529
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/COVID19_ACS2019_view/FeatureServer
- Layer: `covid19_acs2019` (`esriGeometryPolygon`)
- Owner: `USA.sdsn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
