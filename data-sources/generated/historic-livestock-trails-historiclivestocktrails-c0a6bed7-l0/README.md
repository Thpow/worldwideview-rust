# Historic Livestock Trails

WorldWideView Rust data-source package for `arcgis.c0a6bed725ee.l0`.

ArcGIS FeatureServer layer 'HistoricLivestockTrails' from 'Historic Livestock Trails'. Historic Livestock Trails for the General Plan in Sevier County Amendment from 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0a6bed725ee4389b0309da5092e33fd
- Service: https://services6.arcgis.com/yVGfJlcJzFU5V5RT/arcgis/rest/services/HISTORIC_CATTLE_ROUTES/FeatureServer
- Layer: `HistoricLivestockTrails` (`esriGeometryPolyline`)
- Owner: `SCGIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
