# Pproem NWS Weather Layer — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.10dad68ba3ff.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'PPROEM NWS Weather Layer'. Weather feed filtered for what PPROEM wants on their public map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10dad68ba3ff4e838725101839db0ad1
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `sara.fant_pproem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
