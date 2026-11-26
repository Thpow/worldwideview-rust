# TSA CWA Precip — TSA Precip

WorldWideView Rust data-source package for `arcgis.a75ead6683ad.l0`.

ArcGIS FeatureServer layer 'TSA Precip' from 'TSA CWA Precip'. Rainfall amounts from the June 8, 1974 significant flash flooding event in eastern Oklahoma.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a75ead6683ad43e5b07096418548ab9b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/TSA_CWA_Precip/FeatureServer
- Layer: `TSA Precip` (`esriGeometryPoint`)
- Owner: `NWS.TSA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
