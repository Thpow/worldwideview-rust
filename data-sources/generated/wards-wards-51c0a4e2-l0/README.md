# Wards (hcgisadmin)

WorldWideView Rust data-source package for `arcgis.51c0a4e2d6d0.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. Electoral Wards in The Highland Council area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51c0a4e2d6d0431b99bf4cb7c926d4b6
- Service: https://services1.arcgis.com/MfbPb778y5QTu2Wv/arcgis/rest/services/Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `hcgisadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
