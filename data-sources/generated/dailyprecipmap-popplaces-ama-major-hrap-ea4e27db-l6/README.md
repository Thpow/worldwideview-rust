# Daily Precip Map — PopPlaces AMA Major HRAP

WorldWideView Rust data-source package for `arcgis.ea4e27db48af.l6`.

ArcGIS FeatureServer layer 'PopPlaces_AMA_Major_HRAP' from 'DailyPrecipMap'. 24 Hour Precip for NWS Amarillo Ending at 7 AM Central Time

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea4e27db48af4e338fba9c2e9e315d77
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/DailyPrecipMap/FeatureServer
- Layer: `PopPlaces_AMA_Major_HRAP` (`esriGeometryPoint`)
- Owner: `NWS.AMA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
