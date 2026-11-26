# Cases current — Current Cases (merrilee)

WorldWideView Rust data-source package for `arcgis.a0c346726173.l0`.

ArcGIS FeatureServer layer 'Current Cases' from 'Cases_current'. A feature layer view used in the Community Impact Dashboard to view current case information. Active is not accurate for cases reported after April 21, 2020. After April 21, 2020, only Confirmed, Deaths and New is accurate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0c346726173429c96ebbd140fcdf930
- Service: https://services1.arcgis.com/X3dmaNvzWUnemDAc/arcgis/rest/services/Cases_current/FeatureServer
- Layer: `Current Cases` (`esriGeometryPolygon`)
- Owner: `merrilee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
