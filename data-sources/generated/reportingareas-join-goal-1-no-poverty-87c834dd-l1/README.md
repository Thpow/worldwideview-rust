# Reporting Areas join — No poverty (d.chacko sdsn)

WorldWideView Rust data-source package for `arcgis.87c834dd2adc.l1`.

ArcGIS FeatureServer layer 'Goal 1: No poverty' from 'ReportingAreas_join'. A feature layer view used to view current SDG indicator metrics for a given set of reporting areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=87c834dd2adc40ecac7db86bbea560ca
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/ReportingAreas_join_c139906a95e742f5ba24cdc2d0e25bdd/FeatureServer
- Layer: `Goal 1: No poverty` (`esriGeometryPolygon`)
- Owner: `d.chacko_sdsn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
