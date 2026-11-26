# Utilities — Utility Poles - 2012

WorldWideView Rust data-source package for `arcgis.0fc73c7c322a.l0`.

ArcGIS FeatureServer layer 'UtilityPoles - 2012' from 'Utilities'. Utility assets and service areas within Marion County. Includes locations of utility poles and large-diameter gas pipelines. This data is used for reference and is not maintained. Electric Service areas were updated July of 2021 from PGE and CPI data layers. See PGE feature service reference layers for updated utility poles.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0fc73c7c322a4bab8c072bd86b0dff9c
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/Utilities/FeatureServer
- Layer: `UtilityPoles - 2012` (`esriGeometryPoint`)
- Owner: `Marion_County`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
