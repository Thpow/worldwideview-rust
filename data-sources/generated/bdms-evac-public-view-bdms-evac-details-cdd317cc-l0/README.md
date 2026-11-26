# BDMS evac public view — BDMS evac Details

WorldWideView Rust data-source package for `arcgis.cdd317cc210c.l0`.

ArcGIS FeatureServer layer 'BDMS_evac_Details' from 'BDMS_evac_public_view'. This is the live evacuation centre status layer updated through the Brisbane Disaster Management System. This is the PRODUCTION version.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cdd317cc210c421392646ff7e4956994
- Service: https://services2.arcgis.com/dEKgZETqwmDAh1rP/arcgis/rest/services/BDMS_evac_view_public/FeatureServer
- Layer: `BDMS_evac_Details` (`esriGeometryPoint`)
- Owner: `BrisbaneCityCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
