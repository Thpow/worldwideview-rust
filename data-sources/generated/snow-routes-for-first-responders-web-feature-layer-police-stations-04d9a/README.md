# Snow Routes for First Responders Web — Police Stations

WorldWideView Rust data-source package for `arcgis.04d9a2fb275d.l0`.

ArcGIS FeatureServer layer 'Police Stations' from 'Snow Routes for First Responders Web Feature Layer'. City and County of Denver snow routes, along with Police and Fire Stations within the City and County of Denver.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04d9a2fb275d4214b1b7105077f2f236
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Snow_routes_for_first_responders_WFL1/FeatureServer
- Layer: `Police Stations` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
