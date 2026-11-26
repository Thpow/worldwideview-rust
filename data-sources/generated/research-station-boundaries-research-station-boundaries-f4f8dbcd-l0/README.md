# Research Station Boundaries

WorldWideView Rust data-source package for `arcgis.f4f8dbcd8499.l0`.

ArcGIS FeatureServer layer 'Research Station Boundaries' from 'Research Station Boundaries'. A FIA BIGMAP feature layer containing research station boundaries for FIA units.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4f8dbcd849949dc84e974cb0b5943c6
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Research_Station_Boundaries/FeatureServer
- Layer: `Research Station Boundaries` (`esriGeometryPolygon`)
- Owner: `USFS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
