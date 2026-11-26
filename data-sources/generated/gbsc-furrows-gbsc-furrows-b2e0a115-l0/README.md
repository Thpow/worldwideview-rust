# GBSC Furrows

WorldWideView Rust data-source package for `arcgis.b2e0a115f23b.l0`.

ArcGIS FeatureServer layer 'GBSC_Furrows' from 'GBSC_Furrows'. GBSC_Furrows is a line/vector geometry type which includes 4405 iceberg Furrows from the Grand Banks Scour Catalogue (GBSC) GeoDatabase. Lines represent digitized centerlines of the furrow troughs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2e0a115f23b437c8f9e4a572bc04edb
- Service: https://services.arcgis.com/9PtzeAadJyclx9t7/arcgis/rest/services/GBSC_Furrows/FeatureServer
- Layer: `GBSC_Furrows` (`esriGeometryPolyline`)
- Owner: `GISLauraS_AGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
