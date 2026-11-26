# Weather Warnings (Fire related, National Weather Service) — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.9b8acf46b6d6.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Weather Warnings (Fire related, National Weather Service)'. This is a linked copy of the NWS Weather Watches and Warning layer, filtered just for wildfire-related warnings.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b8acf46b6d64b3dbfd99cd609097eb7
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/ArcGIS/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `pdoherty_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
