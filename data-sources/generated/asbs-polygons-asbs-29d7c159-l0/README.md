# ASBS Polygons — ASBS

WorldWideView Rust data-source package for `arcgis.29d7c159efe2.l0`.

ArcGIS FeatureServer layer 'ASBS' from 'ASBS Polygons'. Areas of Special Biological Significance are 34 ocean areas monitored and maintained for water quality by the State Water Resources Control Board. Discharge points are the sites listed in Caltrans' NPDES Stormwater Discharge Permit.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29d7c159efe2498fa59fd6f124e05e37
- Service: https://services3.arcgis.com/uYrPnJ33AoJIVlaW/arcgis/rest/services/ASBS_Polygons/FeatureServer
- Layer: `ASBS` (`esriGeometryPolygon`)
- Owner: `ScottMeyer_OWP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
