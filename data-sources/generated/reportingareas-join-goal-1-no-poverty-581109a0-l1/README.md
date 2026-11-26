# Reporting Areas join — No poverty (adminbfdatahub)

WorldWideView Rust data-source package for `arcgis.581109a04198.l1`.

ArcGIS FeatureServer layer 'Goal 1: No poverty' from 'ReportingAreas_join'. A feature layer view used to view current SDG indicator metrics for a given set of reporting areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=581109a0419847be822eb033f104dbad
- Service: https://services5.arcgis.com/0JuzYl0XxdR9pKVQ/arcgis/rest/services/ReportingAreas_join_f1edfcab3a4a4525857bae6c9105dc1e/FeatureServer
- Layer: `Goal 1: No poverty` (`esriGeometryPolygon`)
- Owner: `adminbfdatahub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
