# GBSC Furrows Directional Mean

WorldWideView Rust data-source package for `arcgis.4730cea10aab.l0`.

ArcGIS FeatureServer layer 'GBSC_Furrows_DirectionalMean' from 'GBSC_Furrows_DirectionalMean'. Linear Directional Mean(orientation only) of GSBC furrows with no associated termination pits.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4730cea10aab4f6bbf5091c1e05ed386
- Service: https://services.arcgis.com/9PtzeAadJyclx9t7/arcgis/rest/services/GBSC_Furrows_DirectionalMean/FeatureServer
- Layer: `GBSC_Furrows_DirectionalMean` (`esriGeometryPolyline`)
- Owner: `GISLauraS_AGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
