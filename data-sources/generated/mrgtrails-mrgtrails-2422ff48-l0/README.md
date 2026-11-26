# MRGTrails

WorldWideView Rust data-source package for `arcgis.2422ff48becb.l0`.

ArcGIS FeatureServer layer 'MRGTrails' from 'MRGTrails'. Mount Revelstoke and Glacier trails as of March 23, 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2422ff48becb43d9b9d013ed0435dc9c
- Service: https://services2.arcgis.com/wCOMu5IS7YdSyPNx/arcgis/rest/services/MRGTrails/FeatureServer
- Layer: `MRGTrails` (`esriGeometryPolyline`)
- Owner: `marieke.maas_APCA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
