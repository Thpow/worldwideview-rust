# LA City Evacuation Areas (Public) — Evacuation Areas

WorldWideView Rust data-source package for `arcgis.5b0a8228b640.l0`.

ArcGIS FeatureServer layer 'Evacuation Areas' from 'LA City Evacuation Areas (Public)'. Evacuations for City of Los Angeles (2021)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b0a8228b6404a0babc5b6a70867f696
- Service: https://services.arcgis.com/xsiPoFK0f7RrxF0D/arcgis/rest/services/LA_City_Evacuation_Areas/FeatureServer
- Layer: `Evacuation Areas` (`esriGeometryPolygon`)
- Owner: `rene.gonzalez_lafd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
