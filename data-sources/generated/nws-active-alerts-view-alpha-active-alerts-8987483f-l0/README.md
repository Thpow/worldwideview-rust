# NWS Active Alerts View (Alpha) — Active Alerts

WorldWideView Rust data-source package for `arcgis.8987483f748f.l0`.

ArcGIS FeatureServer layer 'Active Alerts' from 'NWS Active Alerts View (Alpha)'. This layer contains active weather alerts issued by the National Weather Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8987483f748f431ab919bacfc95cbbec
- Service: https://services1.arcgis.com/dOFzdrPdRgtU4fRo/arcgis/rest/services/NWS_Active_Alerts_(Alpha)_view/FeatureServer
- Layer: `Active Alerts` (`esriGeometryPolygon`)
- Owner: `charm_owner_ps_cc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
