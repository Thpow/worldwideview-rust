# Reporting Areas join — No poverty (apfister sdg)

WorldWideView Rust data-source package for `arcgis.bda233b6803b.l1`.

ArcGIS FeatureServer layer 'Goal 1: No poverty' from 'ReportingAreas_join'. A feature layer view used to view current SDG indicator metrics for a given set of reporting areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bda233b6803b4572b529988ab2923a70
- Service: https://services3.arcgis.com/7pxWboj3YvCWYdcm/arcgis/rest/services/ReportingAreas_join_f4a5e4596c524d5d9d50cb60415f9ef8/FeatureServer
- Layer: `Goal 1: No poverty` (`esriGeometryPolygon`)
- Owner: `apfister_sdg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
