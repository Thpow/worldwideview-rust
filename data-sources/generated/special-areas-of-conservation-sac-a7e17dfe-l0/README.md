# Special Areas of Conservation — SAC

WorldWideView Rust data-source package for `arcgis.a7e17dfe2b28.l0`.

ArcGIS FeatureServer layer 'SAC' from 'Special Areas of Conservation'. This service depicts the location and details of the Northern Ireland Environment Agency (NIEA) protected sites SAC database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7e17dfe2b284544848259eb3b26eb6d
- Service: https://services-eu1.arcgis.com/kswen6BYexuc1SUk/arcgis/rest/services/SAC/FeatureServer
- Layer: `SAC` (`esriGeometryPolygon`)
- Owner: `Richard.joss_DAERANI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
