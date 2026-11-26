# USGS Stream Gauges view — USGS Stream Gauges

WorldWideView Rust data-source package for `arcgis.67765afff264.l0`.

ArcGIS FeatureServer layer 'USGS Stream Gauges' from 'USGS_Stream_Gauges_view'. Surrounding seven county USGS stream gauge reading for elevation and flow rate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67765afff2644282b81f6c3c65431c8b
- Service: https://services.arcgis.com/5ZjkDcAQQjFnTEkh/arcgis/rest/services/USGS_Stream_Gauges_view/FeatureServer
- Layer: `USGS Stream Gauges` (`esriGeometryPoint`)
- Owner: `esriadmin@wilco.org_WILCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
