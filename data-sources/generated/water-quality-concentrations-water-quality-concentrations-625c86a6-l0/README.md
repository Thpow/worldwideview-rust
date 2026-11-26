# Water Quality Concentrations

WorldWideView Rust data-source package for `arcgis.625c86a6a2f8.l0`.

ArcGIS FeatureServer layer 'Water Quality Concentrations' from 'Water Quality Concentrations'. Data used in the Water Quality Index (WQI) web map & dashboard, which is featured in TRCA's Watershed and Ecosystems Reporting Hub.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=625c86a6a2f84e7689521f8a479b71b0
- Service: https://services1.arcgis.com/d0ZCwU7eGKVeNiEE/arcgis/rest/services/RWMP_Stations_2021Medians_6Parameters/FeatureServer
- Layer: `Water Quality Concentrations` (`esriGeometryPoint`)
- Owner: `trca_d.macleod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
