# Soil R Factor

WorldWideView Rust data-source package for `arcgis.0517bcb881c3.l0`.

ArcGIS FeatureServer layer 'RFactor' from 'Soil R Factor'. R is the rainfall-runoff erosivity factor

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0517bcb881c343f595e0bedbe70632a6
- Service: https://services3.arcgis.com/uYrPnJ33AoJIVlaW/arcgis/rest/services/Soil_R_Factor/FeatureServer
- Layer: `RFactor` (`esriGeometryPolyline`)
- Owner: `ScottMeyer_OWP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
