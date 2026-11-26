# Icbms

WorldWideView Rust data-source package for `arcgis.f8098596a3a9.l0`.

ArcGIS FeatureServer layer 'icbms' from 'ICBMs'. Nuclear missile silos in the US

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f8098596a3a9445bb03cb38795528cd3
- Service: https://services.arcgis.com/pmcEyn9tLWCoX7Dm/arcgis/rest/services/ICBMs/FeatureServer
- Layer: `icbms` (`esriGeometryPoint`)
- Owner: `rexhansenafo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
