# NZTA Traffic Cameras — nzta cameras 0 (Open.Data NZTA)

WorldWideView Rust data-source package for `arcgis.893d8a697d7f.l0`.

ArcGIS FeatureServer layer 'nzta_cameras_0' from 'NZTA Traffic Cameras'. This layer shows all the live traffic cameras on the state highway network from NZTA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=893d8a697d7f418f87392fb1222f5b95
- Service: https://services.arcgis.com/CXBb7LAjgIIdcsPt/arcgis/rest/services/LiveCamerasNZTA_Public_View/FeatureServer
- Layer: `nzta_cameras_0` (`esriGeometryPoint`)
- Owner: `Open.Data_NZTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
