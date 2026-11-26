# reserve_offices: reserve_offices

WorldWideView Rust data-source package for `arcgis.d511009ea72f.l0`.

ArcGIS FeatureServer layer 'reserve_offices' from 'reserve_offices'. To identify NC Coastal Reserve offices along the coast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d511009ea72f418880de2c8e2ca0452f
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/reserve_offices/FeatureServer
- Layer: `reserve_offices` (`esriGeometryPoint`)
- Owner: `elizabeth.pinnix_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
