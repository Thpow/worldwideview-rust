# ncov cases — Deaths

WorldWideView Rust data-source package for `arcgis.419c0176150a.l0`.

ArcGIS FeatureServer layer 'Deaths' from 'ncov_cases'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=419c0176150a458a901237e8ced4155a
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/ArcGIS/rest/services/ncov_cases/FeatureServer
- Layer: `Deaths` (`esriGeometryPoint`)
- Owner: `jakc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
