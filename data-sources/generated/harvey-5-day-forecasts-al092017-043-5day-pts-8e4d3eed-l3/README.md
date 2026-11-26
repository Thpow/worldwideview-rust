# Harvey_5_day_Forecasts: al092017-043_5day_pts

WorldWideView Rust data-source package for `arcgis.8e4d3eed52cb.l3`.

ArcGIS FeatureServer layer 'al092017-043_5day_pts' from 'Harvey_5_day_Forecasts'. Harvey 5-day forecasts from Aug 16 - Sep 2, with points, line, ensemble envelope, and impacted shoreline where applicable (CAUTION: 43 forecast datasets, ~100 map layers)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e4d3eed52cb450c9535e996e189dce1
- Service: https://services7.arcgis.com/M1GdIfrBNFtdTD7r/arcgis/rest/services/Harvey_5_day_Forecasts/FeatureServer
- Layer: `al092017-043_5day_pts` (`esriGeometryPoint`)
- Owner: `CUAHSI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
