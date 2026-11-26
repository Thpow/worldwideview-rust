# TNC Grays Reef Data — GRNMS Dive Sites

WorldWideView Rust data-source package for `arcgis.ba859c2e61e9.l0`.

ArcGIS FeatureServer layer 'GRNMSDiveSites' from 'TNC_Grays_Reef_Data'. Data displaying Grays Reef dive sites, buoys, RA points, and landcover type information. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba859c2e61e94faa87a843b65924487e
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/TNC_Grays_Reef_Data/FeatureServer
- Layer: `GRNMSDiveSites` (`esriGeometryPoint`)
- Owner: `danielle.oxman_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
