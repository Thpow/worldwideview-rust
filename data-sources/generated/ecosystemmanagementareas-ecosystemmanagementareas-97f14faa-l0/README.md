# Ecosystem Management Areas

WorldWideView Rust data-source package for `arcgis.97f14faaab9b.l0`.

ArcGIS FeatureServer layer 'EcosystemManagementAreas' from 'EcosystemManagementAreas'. To show where special treatment zones exist in Bay County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=97f14faaab9b400393b81628fc949cf3
- Service: https://services1.arcgis.com/QB0VWfqR9MD4lF0F/arcgis/rest/services/EcosystemManagementAreas/FeatureServer
- Layer: `EcosystemManagementAreas` (`esriGeometryPolygon`)
- Owner: `BayCounty_GISadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
