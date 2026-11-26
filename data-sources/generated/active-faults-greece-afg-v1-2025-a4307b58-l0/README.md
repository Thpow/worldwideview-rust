# Active Faults Greece — AFG 2025

WorldWideView Rust data-source package for `arcgis.a4307b58b183.l0`.

ArcGIS FeatureServer layer 'AFG_v1_2025' from 'Active Faults Greece'. Active Faults Greece as a hosted service of AFG_v1_2025 suitable for use at 1:25,000 scale.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4307b58b1834698bbeded0169a6bac3
- Service: https://services2.arcgis.com/T7iULq65Kp9Elquk/arcgis/rest/services/Active_Faults_Greece/FeatureServer
- Layer: `AFG_v1_2025` (`esriGeometryPolyline`)
- Owner: `vasiliki.mouslopoulou_NOAIG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
