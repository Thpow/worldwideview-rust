# Halfmile Point 2018 — Mile Marker

WorldWideView Rust data-source package for `arcgis.a6e3a0aa61f1.l0`.

ArcGIS FeatureServer layer 'Mile_Marker' from 'Halfmile Point 2018'. This dataset contains all of the point data from the most recent Halfmile Project in 2018. It includes mile markers and various waypoints.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6e3a0aa61f1444e87ab7fb9ca37b65e
- Service: https://services5.arcgis.com/ZldHa25efPFpMmfB/arcgis/rest/services/Halfmile_Point_2018/FeatureServer
- Layer: `Mile_Marker` (`esriGeometryPoint`)
- Owner: `PCTA_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
