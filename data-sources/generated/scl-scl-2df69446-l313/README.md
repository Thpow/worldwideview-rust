# SCL: SCL

WorldWideView Rust data-source package for `arcgis.2df694468950.l313`.

ArcGIS FeatureServer layer 'SCL' from 'SCL'. File contains polyline features that represent Street Centerline (SCL) and data for roadways within Clark County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2df694468950427c83e71f83122cd537
- Service: https://services1.arcgis.com/F1v0ufATbBQScMtY/arcgis/rest/services/SCL/FeatureServer
- Layer: `SCL` (`esriGeometryPolyline`)
- Owner: `OfficeOfGIS_LasVegas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
