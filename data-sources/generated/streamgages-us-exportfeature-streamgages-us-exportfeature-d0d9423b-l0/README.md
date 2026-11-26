# StreamGages US Export Feature

WorldWideView Rust data-source package for `arcgis.d0d9423b7dd9.l0`.

ArcGIS FeatureServer layer 'StreamGages_US_ExportFeature' from 'StreamGages_US_ExportFeature'. USGS stream gages for the Detroit River and Rouge River/River Rouge.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0d9423b7dd9495f8ef8c458c9fa0f30
- Service: https://services1.arcgis.com/4ezfu5dIwH83BUNL/arcgis/rest/services/StreamGages_US_ExportFeature/FeatureServer
- Layer: `StreamGages_US_ExportFeature` (`esriGeometryPoint`)
- Owner: `kvelikov_umich`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
