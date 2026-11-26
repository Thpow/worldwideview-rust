# Soil K Factor — KFactor 0

WorldWideView Rust data-source package for `arcgis.6e0fcba53f7c.l0`.

ArcGIS FeatureServer layer 'KFactor_0' from 'Soil K Factor'. The soil-erodibility factor (K) represents: (1) the susceptibility of soil or surface material to erosion, (2) the transportability of the sediment, and (3) the amount and rate of runoff given a particular rainfall input, as measured under a standard condition. Fine-textured soils that are high in clay have low K values (about 0.05 to 0.15) because

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e0fcba53f7c4c8e9547020841ef5d22
- Service: https://services3.arcgis.com/uYrPnJ33AoJIVlaW/arcgis/rest/services/KFactor/FeatureServer
- Layer: `KFactor_0` (`esriGeometryPolygon`)
- Owner: `ScottMeyer_OWP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
