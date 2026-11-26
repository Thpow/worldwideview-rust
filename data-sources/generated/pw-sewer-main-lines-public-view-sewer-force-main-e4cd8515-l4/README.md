# PW Sewer Main Lines Public View — Sewer Force Main

WorldWideView Rust data-source package for `arcgis.e4cd8515a5c3.l4`.

ArcGIS FeatureServer layer 'Sewer Force Main' from 'PW Sewer Main Lines Public View'. These lines depict the sewer main lines as part of the City of Gig Harbor's Waste Water management system. This includes both gravity and force sewer mains.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4cd8515a5c341a58cfaa4f61bb361d7
- Service: https://services3.arcgis.com/FjNT4j1knnY5Wsw5/arcgis/rest/services/Sewer_Main_Lines_Public_View/FeatureServer
- Layer: `Sewer Force Main` (`esriGeometryPolyline`)
- Owner: `simmonsm_GigHarbor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
