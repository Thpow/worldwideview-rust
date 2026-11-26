# Traffic - DPW Road Closures (Public) — DPW Road Closures

WorldWideView Rust data-source package for `arcgis.0512caf445ed.l3`.

ArcGIS FeatureServer layer 'DPW_RoadClosures' from 'Traffic - DPW Road Closures (Public)'. Live public feed from County DPW of current and planned road closures. Source data is hosted in the County GIS Portal.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0512caf445ed462b859862ce58d0dfdc
- Service: https://gis-public.sandiegocounty.gov/arcgis/rest/services/Hosted/RoadClosures_PublicPopUp/FeatureServer
- Layer: `DPW_RoadClosures` (`esriGeometryPoint`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
