# Dry Well Counties layer

WorldWideView Rust data-source package for `arcgis.3c0ba50e60a8.l1`.

ArcGIS FeatureServer layer 'DryWellCounties_layer' from 'DryWellCounties_layer'. Dry Well Survey results joined with Maine counties feature.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c0ba50e60a8444faed5a4a938e1d161
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/DryWellCounties_layer/FeatureServer
- Layer: `DryWellCounties_layer` (`esriGeometryPolygon`)
- Owner: `Paul.Styslinger@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
