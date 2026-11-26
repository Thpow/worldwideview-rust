# BCWS Active Fires Public View — BCWS ActiveFires Points

WorldWideView Rust data-source package for `arcgis.af409553c685.l0`.

ArcGIS FeatureServer layer 'BCWS_ActiveFires_Points' from 'BCWS Active Fires Public View'. Current Fire Locations from BC Wildfire Service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af409553c68545f4aa9fc7dc8adcaed3
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/BCWS_ActiveFires_PublicView/FeatureServer
- Layer: `BCWS_ActiveFires_Points` (`esriGeometryPoint`)
- Owner: `ColumbiaShuswap_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
