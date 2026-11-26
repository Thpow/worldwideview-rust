# ACARS Points

WorldWideView Rust data-source package for `arcgis.07be75fd1b53.l1`.

ArcGIS FeatureServer layer 'ACARS_Points' from 'ACARS_Points'. Last data point recorded with Aircraft Communications Addressing and Reporting System (ACARS) .

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07be75fd1b5341e88fb96de9d22ba487
- Service: https://services1.arcgis.com/wfNKYeHsOyaFyPw3/arcgis/rest/services/ACARS_Points/FeatureServer
- Layer: `ACARS_Points` (`esriGeometryPoint`)
- Owner: `geoscienceaustralia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
