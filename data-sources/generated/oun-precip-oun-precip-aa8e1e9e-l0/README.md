# OUN precip

WorldWideView Rust data-source package for `arcgis.aa8e1e9ea2dc.l0`.

ArcGIS FeatureServer layer 'OUN Precip' from 'OUN precip'. Rainfall amounts from June 8, 1974 flash flooding in central Oklahoma.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa8e1e9ea2dc4e19adba7d8fdfe3242a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/OUN_precip/FeatureServer
- Layer: `OUN Precip` (`esriGeometryPoint`)
- Owner: `NWS.TSA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
