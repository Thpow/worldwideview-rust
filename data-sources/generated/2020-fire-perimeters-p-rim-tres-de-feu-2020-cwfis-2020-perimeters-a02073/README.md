# 2020 perimeters

WorldWideView Rust data-source package for `arcgis.a0207311d441.l0`.

ArcGIS FeatureServer layer '2020_perimeters' from '2020 Fire Perimeters / Périmètres de feu 2020 (CWFIS)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0207311d4414c0e9ae381a4d531158d
- Service: https://services.arcgis.com/txWDfZ2LIgzmw5Ts/arcgis/rest/services/2020_perimeters/FeatureServer
- Layer: `2020_perimeters` (`esriGeometryPolygon`)
- Owner: `naomi.geo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
