# Tornado Warning — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.a19677886a0a.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Tornado Warning'. Tornado warnings from the National Weather Service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a19677886a0a45a7b605a3db39c4f9a6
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
