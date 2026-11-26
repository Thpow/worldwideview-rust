# Local Storm Reports

WorldWideView Rust data-source package for `arcgis.b679d5f33524.l0`.

ArcGIS FeatureServer layer 'Local Storm Reports' from '2017/04/05 - Alabama Severe Weather'. April 5, 2017 Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b679d5f335244adc9e0ef54fa7c39c53
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/04052017_AlabamaSevereWeather/FeatureServer
- Layer: `Local Storm Reports` (`esriGeometryPoint`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
