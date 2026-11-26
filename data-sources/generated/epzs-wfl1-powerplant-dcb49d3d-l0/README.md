# EPZs — PowerPlant

WorldWideView Rust data-source package for `arcgis.dcb49d3d6661.l0`.

ArcGIS FeatureServer layer 'PowerPlant' from 'EPZs_WFL1'. Emergency Planning Zones for Monticello Nuclear Generating Plant

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcb49d3d666141ae865c65a6cf6dd6e3
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/EPZs_WFL1/FeatureServer
- Layer: `PowerPlant` (`esriGeometryPoint`)
- Owner: `imho0029_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
