# Smoke Testing

WorldWideView Rust data-source package for `arcgis.d6b50c81a0ea.l0`.

ArcGIS FeatureServer layer 'SmokeTesting' from 'Smoke Testing'. Smoke testing layer from Fairfield consultant to be used with WPCA layers in town viewer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6b50c81a0ea4d17a892449d8fdc0a86
- Service: https://services.arcgis.com/IzCLn1q8U511eQsa/arcgis/rest/services/Smoke_Testing/FeatureServer
- Layer: `SmokeTesting` (`esriGeometryPoint`)
- Owner: `HooverGBRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
