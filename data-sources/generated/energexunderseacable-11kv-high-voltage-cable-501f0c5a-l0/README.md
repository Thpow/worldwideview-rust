# Energex Undersea Cable — 11kV High Voltage Cable

WorldWideView Rust data-source package for `arcgis.501f0c5a7a3f.l0`.

ArcGIS FeatureServer layer '11kV High Voltage Cable' from 'EnergexUnderseaCable'. Extract of overhead and underground conductors, distribution and zone substations, poles and pillars as at 01/03/2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=501f0c5a7a3f42b38b9a37421d130590
- Service: https://services.arcgis.com/33eHbTVqo7gtiCE8/arcgis/rest/services/EnergexUnderseaCable/FeatureServer
- Layer: `11kV High Voltage Cable` (`esriGeometryPolyline`)
- Owner: `contentowner.ergon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
