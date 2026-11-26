# asset Inventory OB — Ball Fields

WorldWideView Rust data-source package for `arcgis.8633412e03a0.l629`.

ArcGIS FeatureServer layer 'Ball Fields' from 'assetInventoryOB'. BCRP asset locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8633412e03a04b9ea5b179aeccf0485d
- Service: https://services1.arcgis.com/UWYHeuuJISiGmgXx/arcgis/rest/services/assetInventoryOB/FeatureServer
- Layer: `Ball Fields` (`esriGeometryPoint`)
- Owner: `baltimore_parks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
