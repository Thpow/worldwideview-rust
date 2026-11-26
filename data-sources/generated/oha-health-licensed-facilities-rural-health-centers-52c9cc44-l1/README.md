# OHA Health Licensed Facilities — Rural Health Centers

WorldWideView Rust data-source package for `arcgis.52c9cc446d31.l1`.

ArcGIS FeatureServer layer 'Rural_Health_Centers' from 'OHA Health Licensed Facilities'. Oregon Health Authority (OHA) Licensed Health Facilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52c9cc446d314597af365f357eb0255d
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/OHA_LFF/FeatureServer
- Layer: `Rural_Health_Centers` (`esriGeometryPoint`)
- Owner: `dhs_heriford`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
