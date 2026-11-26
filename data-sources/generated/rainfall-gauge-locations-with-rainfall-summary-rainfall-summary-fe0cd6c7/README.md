# Rainfall Gauge Locations with Rainfall Summary

WorldWideView Rust data-source package for `arcgis.fe0cd6c7b4e0.l0`.

ArcGIS FeatureServer layer 'rainfall_summary' from 'Rainfall Gauge Locations with Rainfall Summary'. Lee County rain gauge locations with rainfall data from the last 24 hours aggregated into summary time periods and updated every 15 minutes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fe0cd6c7b4e04ee5bec8e5e2935bfb2d
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/Rainfall_Summary_Live_Feed/FeatureServer
- Layer: `rainfall_summary` (`esriGeometryPoint`)
- Owner: `ITTENBJD@Lee_County_FL.gov_LeeGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
