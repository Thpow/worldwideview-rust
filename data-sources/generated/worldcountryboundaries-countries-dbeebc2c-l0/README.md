# World Country Boundaries — countries (cooper.storymaps)

WorldWideView Rust data-source package for `arcgis.dbeebc2c4d70.l0`.

ArcGIS FeatureServer layer 'countries' from 'WorldCountryBoundaries'. Country borders

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbeebc2c4d704e07a91d43201fab308e
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/WorldCountryBoundaries/FeatureServer
- Layer: `countries` (`esriGeometryPolygon`)
- Owner: `cooper.storymaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
