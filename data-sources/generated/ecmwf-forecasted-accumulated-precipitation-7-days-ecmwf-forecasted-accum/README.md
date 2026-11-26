# ECMWF Forecasted Accumulated Precipitation - 7 days — ECMWF Forecasted Accumulated

WorldWideView Rust data-source package for `arcgis.724003594603.l0`.

ArcGIS FeatureServer layer 'ECMWF_Forecasted_Accumulated_Precipitation___168_hrs' from 'ECMWF Forecasted Accumulated Precipitation - 7 days'. This polygon layer shows polygonal precipitation classes from the ECMWF medium-range model, representing accumulated precip amounts across the forecast domain. Users can quickly identify areas expecting higher or lower rainfall/snowfall totals without focusing on watershed boundaries. We are intersested in the forecast period of 7 days.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=724003594603450bae683952ca81b625
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/ECMWF_Forecasted_Accumulated_Precipitation_7_days/FeatureServer
- Layer: `ECMWF_Forecasted_Accumulated_Precipitation___168_hrs` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
