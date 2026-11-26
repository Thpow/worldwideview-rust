# Survey Points (3f247d)

WorldWideView Rust data-source package for `arcgis.b9cc9d578311.l1`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2017/08/31 - TD Harvey Severe Weather'. August 31, 2017 Tropical Depression Harvey Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b9cc9d57831142ab8940b29457944727
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/08312017_HarveySevereWx/FeatureServer
- Layer: `SurveyPoints` (`esriGeometryPoint`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
