# San Patricio CAD Additional Data — Reinvestment Zones

WorldWideView Rust data-source package for `arcgis.652d45497f9e.l1`.

ArcGIS FeatureServer layer 'ReinvestmentZones' from 'SanPatricioCADAdditionalData'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=652d45497f9e4a358c100ca054857452
- Service: https://services8.arcgis.com/EPyTHdGc5BhnbNty/arcgis/rest/services/SanPatricioCADAdditionalData/FeatureServer
- Layer: `ReinvestmentZones` (`esriGeometryPolygon`)
- Owner: `bis_sanpatriciocad`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
