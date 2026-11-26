# Red Flag Warning — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.25f2b8e3fc80.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Red Flag Warning'. Red flag warnings from the National Weather Service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25f2b8e3fc804b33b312f28afe32b670
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `slevitt_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
