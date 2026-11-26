# Major Maritime Ports

WorldWideView Rust data-source package for `arcgis.8de4fa3964d2.l0`.

ArcGIS FeatureServer layer 'Maritime_Ports' from 'Major Maritime Ports'. Major ports is a point feature dataset showing resource export ports, maintained by Geoscience Australia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8de4fa3964d2442d98d222f9e8c1ca1c
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/Major_Maritime_Ports_vw/FeatureServer
- Layer: `Maritime_Ports` (`esriGeometryPoint`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
