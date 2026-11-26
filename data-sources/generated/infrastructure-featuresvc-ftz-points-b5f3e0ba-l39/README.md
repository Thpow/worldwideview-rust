# Infrastructure featureSvc — FTZ points

WorldWideView Rust data-source package for `arcgis.b5f3e0ba300f.l39`.

ArcGIS FeatureServer layer 'FTZ_points' from 'Infrastructure_featureSvc'. Data used in WEDC's infrastructure story map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b5f3e0ba300f47d18c2a5b8f7c14e668
- Service: https://services2.arcgis.com/xkpZtaTA2F05Vq7i/arcgis/rest/services/WEDC_Infrastructure/FeatureServer
- Layer: `FTZ_points` (`esriGeometryPoint`)
- Owner: `wedc_uww_partner`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
