# Boundaries — Railway stations

WorldWideView Rust data-source package for `arcgis.e0e5381c474e.l0`.

ArcGIS FeatureServer layer 'Railway stations' from 'Boundaries'. This feature layer shows Brisbane City Council suburb boundaries, Local Government Area boundaries, railway lines and railway stations within South East Queensland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0e5381c474e4ef88eb43208b6e2ad85
- Service: https://services2.arcgis.com/dEKgZETqwmDAh1rP/arcgis/rest/services/Boundaries/FeatureServer
- Layer: `Railway stations` (`esriGeometryPoint`)
- Owner: `BrisbaneCityCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
