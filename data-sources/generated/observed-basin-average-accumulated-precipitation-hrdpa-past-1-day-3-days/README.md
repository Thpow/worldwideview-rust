# Observed Basin-Average Accumulated Precipitation (HRDPA - Past 1 day, 3 days & 7 days)

WorldWideView Rust data-source package for `arcgis.5fa8d7e44894.l0`.

ArcGIS FeatureServer layer 'Observed_Basin_Average_Accumulated_Precipitation__HRDPA___Past_1day__3_days___7_days_' from 'Observed Basin-Average Accumulated Precipitation (HRDPA - Past 1 day, 3 days & 7 days)'. This polygon layer depicts sub-basin average observed precipitation from the High Resolution Deterministic Precipitation Analysis (HRDPA). Offers insight into how much rain/snow actually fell across each watershed in the past observation period. Observation periods we are interested are for past 1 day, 3 days and 7 days.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5fa8d7e448944e9d84b06420696b127e
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/HRDPA_SubBasins_Precipitation_Distribution_Past_1day_3_days__7_days/FeatureServer
- Layer: `Observed_Basin_Average_Accumulated_Precipitation__HRDPA___Past_1day__3_days___7_days_` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
