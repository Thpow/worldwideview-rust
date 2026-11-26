# hwys: hwys

WorldWideView Rust data-source package for `arcgis.698b51c9db86.l0`.

ArcGIS FeatureServer layer 'hwys' from 'hwys'. This layer depicts highways for use in COVID related dashboards.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=698b51c9db86489f8cc329cf8f56fb52
- Service: https://services.arcgis.com/su8ic9KbA7PYVxPS/arcgis/rest/services/hwys/FeatureServer
- Layer: `hwys` (`esriGeometryPolyline`)
- Owner: `PHES_AGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
