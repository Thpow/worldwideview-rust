# World Country Boundaries — countries

WorldWideView Rust data-source package for `arcgis.9718d65fa9f3.l0`.

ArcGIS FeatureServer layer 'countries' from 'WorldCountryBoundaries'. Country borders

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9718d65fa9f34f2f94072613938bdb76
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/WorldCountryBoundaries/FeatureServer
- Layer: `countries` (`esriGeometryPolygon`)
- Owner: `depremarc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
