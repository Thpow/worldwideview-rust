# EPLAN District PLAN Layers — Historic Heritage Items

WorldWideView Rust data-source package for `arcgis.e3cdf5f3d14f.l8`.

ArcGIS FeatureServer layer 'Historic Heritage Items' from 'EPLAN DISTRICT PLAN LAYERS'. Layers for SDC’s Operative District Plan embedded into SDC's ePlan created by Isovist. (see https://eplan.southlanddc.govt.nz/eplan and the test site https://eplan.southlanddc.govt.nz/eplan-internal).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3cdf5f3d14f4535b8f62041db8363c2
- Service: https://services7.arcgis.com/XzQIGWOKjRuVk0Xy/arcgis/rest/services/EPLAN_DISTRICT_PLAN_LAYERS/FeatureServer
- Layer: `Historic Heritage Items` (`esriGeometryPoint`)
- Owner: `SDCGISPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
