# Special Flood Hazard Area — SFHA Clip FEMA

WorldWideView Rust data-source package for `arcgis.77325bacff37.l0`.

ArcGIS FeatureServer layer 'SFHA_Clip_FEMA' from 'Special Flood Hazard Area'. Special Flood Hazard Area provided by FEMA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77325bacff37499cb66ad9521dbf94a1
- Service: https://services5.arcgis.com/cmcEK45KcVMmaCd7/arcgis/rest/services/SpecialFloodHazardArea/FeatureServer
- Layer: `SFHA_Clip_FEMA` (`esriGeometryPolygon`)
- Owner: `gis@co.adams.wi.us`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
