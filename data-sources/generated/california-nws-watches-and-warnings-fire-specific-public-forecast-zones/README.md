# California - NWS Watches and Warnings - Fire Specific — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.6b56d1f574d7.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'California - NWS Watches and Warnings - Fire Specific'. This view focuses on fire weather watches and red flag warnings in California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b56d1f574d746028d00406dc56df9fa
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
