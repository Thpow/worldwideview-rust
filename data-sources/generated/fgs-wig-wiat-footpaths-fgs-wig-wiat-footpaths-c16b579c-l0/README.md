# FGS WIG WIAT Footpaths

WorldWideView Rust data-source package for `arcgis.c16b579cfb77.l0`.

ArcGIS FeatureServer layer 'FGS_WIG_WIAT_Footpaths' from 'FGS WIG WIAT Footpaths'. This dataset identifies areas approved for WIAT Footpaths under FGS. Urban woodlands are those located within one kilometer of settlements with a population of over 2000 people.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c16b579cfb7744288cfe84c343821661
- Service: https://services9.arcgis.com/RCPJF8Z8BrfjscvL/arcgis/rest/services/FGS_WIG_WIAT_Footpaths/FeatureServer
- Layer: `FGS_WIG_WIAT_Footpaths` (`esriGeometryPolyline`)
- Owner: `Scottish.Forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
