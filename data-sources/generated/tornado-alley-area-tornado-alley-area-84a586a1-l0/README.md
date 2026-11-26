# Tornado Alley Area

WorldWideView Rust data-source package for `arcgis.84a586a179ba.l0`.

ArcGIS FeatureServer layer 'Tornado Alley Area' from 'Tornado Alley Area'. Areas in Virginia that experience the most tornadic activity from 1950 - 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84a586a179ba460bafa7856a0c5cbd2f
- Service: https://services.arcgis.com/2DbqGRRQS9wbBetw/arcgis/rest/services/Tornado_Alley_Area/FeatureServer
- Layer: `Tornado Alley Area` (`esriGeometryPolygon`)
- Owner: `c3davis@odu.edu_ODU_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
