# CQCN Railway Corridor and Track Network — CQCN Railway Corridor

WorldWideView Rust data-source package for `arcgis.14e5673208d9.l1`.

ArcGIS FeatureServer layer 'CQCN Railway Corridor' from 'CQCN Railway Corridor and Track Network'. Rail network corridor, track and access road layers for the CQCN rail system in Queensland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14e5673208d94158a4b5d0b6b5e561a3
- Service: https://services-ap1.arcgis.com/22SoQyN5G8T8opSx/arcgis/rest/services/TRAN_Railway_Tracks_CQCN/FeatureServer
- Layer: `CQCN Railway Corridor` (`esriGeometryPolyline`)
- Owner: `diana.vegamarin_aurizonwebmap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
