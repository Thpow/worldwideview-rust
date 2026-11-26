# 2025 MEG StormData

WorldWideView Rust data-source package for `arcgis.bd82b29aab5c.l0`.

ArcGIS FeatureServer layer '2025_MEG_StormData' from '2025 MEG StormData'. Storm Data from the Memphis, TN Weather Forecast Office in 2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd82b29aab5c45349188776e1417bf32
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2025_MEG_StormData/FeatureServer
- Layer: `2025_MEG_StormData` (`esriGeometryPoint`)
- Owner: `NWS.MEG_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
