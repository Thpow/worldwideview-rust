# Active Faults

WorldWideView Rust data-source package for `arcgis.e8b46d97c4e2.l0`.

ArcGIS FeatureServer layer 'Active Faults' from 'Active_Faults'. A layer representing the location of the active faults in the Philippines. A fault is a break, fracture, fissure or zone of weakness where movement or displacement had occured or may occur again. An active fault is a fault that has moved within the last 10,000 years. It shows evidence or has documented history of its recent movement.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8b46d97c4e245bf916a1c6a85b25efa
- Service: https://services1.arcgis.com/IwZZTMxZCmAmFYvF/arcgis/rest/services/Active_Faults/FeatureServer
- Layer: `Active Faults` (`esriGeometryPolyline`)
- Owner: `dpwh_dasadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
