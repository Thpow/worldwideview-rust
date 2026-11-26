# Solar Farm Suitability

WorldWideView Rust data-source package for `arcgis.4358e1e31941.l0`.

ArcGIS FeatureServer layer 'Solar Farm Suitability' from 'Solar Farm Suitability_WFL1'. A map depicting the most suitable areas within Yuma County to build a solar farm.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4358e1e319414a068eeb059153a5a95b
- Service: https://services1.arcgis.com/Hq25QaB70BoKJFTa/arcgis/rest/services/Solar_Farm_Suitability_WFL1/FeatureServer
- Layer: `Solar Farm Suitability` (`esriGeometryPolygon`)
- Owner: `msanavi@samford.edu_Samford`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
