# Eastern CO Research Station EO — EO Eastern CO Research

WorldWideView Rust data-source package for `arcgis.1d630347269a.l0`.

ArcGIS FeatureServer layer 'EO_Eastern_CO_Research' from 'Eastern_CO_Research_Station_EO'. EOs for the Eastern Colorado Research Station. This is in preparation for taking the ESS501 students to this site.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d630347269a436cafa7739672d8a1e3
- Service: https://services1.arcgis.com/KNdRU5cN6ENqCTjk/arcgis/rest/services/Eastern_CO_Research_Station_EO/FeatureServer
- Layer: `EO_Eastern_CO_Research` (`esriGeometryPolygon`)
- Owner: `cnhp_tom`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
