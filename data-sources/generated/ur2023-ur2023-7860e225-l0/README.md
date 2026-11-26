# UR2023: UR2023

WorldWideView Rust data-source package for `arcgis.7860e225ca4c.l0`.

ArcGIS FeatureServer layer 'UR2023' from 'UR2023'. This dataset is the definitive version of the annually released urban rural (UR) boundaries as at 1 January 2023 as defined by Stats NZ (the custodian),... For use in the Place Summaries app

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7860e225ca4c467196e072eb9076b871
- Service: https://services2.arcgis.com/vKb0s8tBIA3bdocZ/arcgis/rest/services/UR2023/FeatureServer
- Layer: `UR2023` (`esriGeometryPolygon`)
- Owner: `StatsNZGeospatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
