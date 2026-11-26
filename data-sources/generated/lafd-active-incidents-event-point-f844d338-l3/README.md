# LAFD Active Incidents — Event Point

WorldWideView Rust data-source package for `arcgis.f844d3381c8f.l3`.

ArcGIS FeatureServer layer 'Event Point' from 'LAFD Active Incidents'. LAFD Active Incidents (Public Data)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f844d3381c8f41f890dd3e117e2d53fa
- Service: https://services.arcgis.com/xsiPoFK0f7RrxF0D/arcgis/rest/services/LAFD_Active_Incidents/FeatureServer
- Layer: `Event Point` (`esriGeometryPoint`)
- Owner: `rene.gonzalez_lafd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
