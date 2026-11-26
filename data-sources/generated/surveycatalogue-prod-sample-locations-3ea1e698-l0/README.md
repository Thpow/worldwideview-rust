# Survey Catalogue PROD — Sample locations

WorldWideView Rust data-source package for `arcgis.3ea1e698483c.l0`.

ArcGIS FeatureServer layer 'Sample locations' from 'SurveyCatalogue_PROD'. NOD Survey Catalogue includes metadata about performed surveys with purpose of discovering mineral deposits on the Norwegian continental shelf.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ea1e698483c40d7b9f5f69df698d2cd
- Service: https://services-eu1.arcgis.com/RPib7qXCWNRDsyk1/arcgis/rest/services/SurveyCatalogue_PROD/FeatureServer
- Layer: `Sample locations` (`esriGeometryPoint`)
- Owner: `app.prod-NPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
