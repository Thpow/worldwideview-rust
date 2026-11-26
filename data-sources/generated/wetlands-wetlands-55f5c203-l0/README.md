# Wetlands (awfran kalcounty)

WorldWideView Rust data-source package for `arcgis.55f5c203d865.l0`.

ArcGIS FeatureServer layer 'Wetlands' from 'Wetlands'. Wetland Areas within Kalamazoo County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55f5c203d8654c41a3b7b6a9f202244b
- Service: https://services3.arcgis.com/RGltUbqpl4h9E3Qh/arcgis/rest/services/Wetlands/FeatureServer
- Layer: `Wetlands` (`esriGeometryPolygon`)
- Owner: `awfran_kalcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
