# SRP Power Generation — PowerGenSRP

WorldWideView Rust data-source package for `arcgis.303580c9d43c.l15`.

ArcGIS FeatureServer layer 'PowerGenSRP' from 'SRP Power Generation'. Map Service for SRP Power Generation Interactive map on SRPNET.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=303580c9d43c447ba18c20bc44afea24
- Service: https://services2.arcgis.com/ICaY8VX3lsUsMBRl/arcgis/rest/services/SRP_Power_Generation/FeatureServer
- Layer: `PowerGenSRP` (`esriGeometryPoint`)
- Owner: `CartoOwner`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
