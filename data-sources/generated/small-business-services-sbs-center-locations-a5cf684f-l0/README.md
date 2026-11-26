# Small Business Services — SBS Center Locations

WorldWideView Rust data-source package for `arcgis.a5cf684fdb97.l0`.

ArcGIS FeatureServer layer 'SBS Center Locations' from 'Small Business Services'. NYC Small Business Services Center locations, featuring information about NYC Business Solutions Centers, Workforce1 Career Centers, and Industrial & Transportation Services Centers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5cf684fdb9748fa9bdc69a695e29ca2
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/SBS_Centers_PROD_view/FeatureServer
- Layer: `SBS Center Locations` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
