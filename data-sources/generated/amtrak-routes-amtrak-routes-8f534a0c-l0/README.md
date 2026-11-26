# Amtrak Routes: Amtrak Routes

WorldWideView Rust data-source package for `arcgis.8f534a0c7468.l0`.

ArcGIS FeatureServer layer 'Amtrak Routes' from 'Amtrak Routes'. Amtrak routes can be used within the public, the Federal Government, rail industry, state DOTs, and academia for mapping and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f534a0c7468483f9837ef93e2e5ebb1
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Amtrak_Routes/FeatureServer
- Layer: `Amtrak Routes` (`esriGeometryPolyline`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
