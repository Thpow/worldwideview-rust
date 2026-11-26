# Earthquake (Liquefaction) - Hazard Extent - DCRRA — hazard seismic liquefaction

WorldWideView Rust data-source package for `arcgis.6ad7f60535a1.l112`.

ArcGIS FeatureServer layer 'hazard_seismic_liquefaction' from 'Earthquake (Liquefaction) - Hazard Extent  - DCRRA'. This earthquake hazard layer represents regions threatened by liquefaction. The criteria for liquefaction is the intersect between potentially liquefiable soils with regions of ground motions exceeding a peak ground acceleration of 0.09 g.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ad7f60535a1453796fe1940dccc8e70
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/hazard_seismic_liquefaction/FeatureServer
- Layer: `hazard_seismic_liquefaction` (`esriGeometryPolygon`)
- Owner: `PX.DCRRA.Edit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
