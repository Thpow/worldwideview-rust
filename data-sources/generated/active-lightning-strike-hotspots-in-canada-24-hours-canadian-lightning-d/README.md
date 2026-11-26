# Active Lightning Strike Hotspots in Canada (24 hours) — Canadian Lightning Detection Network

WorldWideView Rust data-source package for `arcgis.8111685ab0ba.l0`.

ArcGIS FeatureServer layer 'Canadian_Lightning_Detection_Network' from 'Active Lightning Strike Hotspots in Canada (24 hours)'. This dataset represents the approximate locations of lightning strike hotspots every 10 minutes over the last 24 hours collected by the Canadian Lightning Detection Network (CLDN), processed and disseminated by Environment Climate and Change Canada (ECCC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8111685ab0ba4fa2a6b1d8c7a5b9eb49
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Active_Lightning_Strikes_in_Canada/FeatureServer
- Layer: `Canadian_Lightning_Detection_Network` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
