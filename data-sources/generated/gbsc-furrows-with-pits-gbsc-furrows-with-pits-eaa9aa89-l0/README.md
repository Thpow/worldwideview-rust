# GBSC Furrows with Pits

WorldWideView Rust data-source package for `arcgis.eaa9aa89925c.l0`.

ArcGIS FeatureServer layer 'GBSC_Furrows_with_Pits' from 'GBSC_Furrows_with_Pits'. Line/Vector geometry type that shows Furrows from the Grand Banks Scour Catalogue Geodatabase with associated termination pits.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eaa9aa89925c4e8798ef20ff521a9f74
- Service: https://services.arcgis.com/9PtzeAadJyclx9t7/arcgis/rest/services/GBSC_Furrows_with_Pits/FeatureServer
- Layer: `GBSC_Furrows_with_Pits` (`esriGeometryPolyline`)
- Owner: `GISLauraS_AGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
