# Earthquake (Coseismic Landslide) - Hazard Extent - DCRRA — hazard coseismic

WorldWideView Rust data-source package for `arcgis.d8a60e61c8f7.l148`.

ArcGIS FeatureServer layer 'hazard_coseismic' from 'Earthquake (Coseismic Landslide) - Hazard Extent  - DCRRA'. This earthquake hazard layer represents regions threatened by coseismic landslide. The criteria for coseismic landslide is the intersect of slopes where ground motions from the 2475-year return period earthquake exceed a slope’s critical acceleration.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8a60e61c8f7428895339544cae8c1b7
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/June_5_coseismic/FeatureServer
- Layer: `hazard_coseismic` (`esriGeometryPolygon`)
- Owner: `PX.DCRRA.Edit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
