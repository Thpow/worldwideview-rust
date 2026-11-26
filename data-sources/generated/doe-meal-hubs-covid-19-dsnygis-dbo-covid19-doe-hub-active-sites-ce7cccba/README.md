# DOE Meal Hubs (COVID-19): DSNYGIS.dbo.COVID19_DOE_HUB_Active_Sites

WorldWideView Rust data-source package for `arcgis.ce7cccbac918.l0`.

ArcGIS FeatureServer layer 'DSNYGIS.dbo.COVID19_DOE_HUB_Active_Sites' from 'DOE Meal Hubs (COVID-19)'. DOE meal hubs sites (Grab and Go) for the COVID-19 response in NYC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce7cccbac9184388867d0d531ba5ea9f
- Service: https://services.arcgis.com/uKN48PkxmWiqJM9q/arcgis/rest/services/DOE_active_hub/FeatureServer
- Layer: `DSNYGIS.dbo.COVID19_DOE_HUB_Active_Sites` (`esriGeometryPoint`)
- Owner: `DSNY_Admin_COVID19`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
