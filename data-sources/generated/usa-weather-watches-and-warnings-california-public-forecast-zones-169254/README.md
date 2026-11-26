# USA Weather Watches and Warnings - California — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.1692540f3793.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'USA Weather Watches and Warnings - California'. A filtered view of USA Weather Watches and Warnings in California

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1692540f37934313b956b77ec08321b4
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
