# Glaciated Landforms (NLWv3) — NLW Landforms

WorldWideView Rust data-source package for `arcgis.689dd753099e.l0`.

ArcGIS FeatureServer layer 'NLW_v3_Landforms' from 'Glaciated Landforms (NLWv3)'. Glaciated landforms are part of the Named Landforms of the World version 3 (NLWv3) collection. Glaciated landforms are formed by either the movement of past glaciers or the deposition of materials when glaciers melt. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=689dd753099e45a9b6347ab0722a78e0
- Service: https://services1.arcgis.com/pf6KDbd8NVL1IUHa/arcgis/rest/services/Glaciated_Landforms_(NLWv3)/FeatureServer
- Layer: `NLW_v3_Landforms` (`esriGeometryPolygon`)
- Owner: `cfrye_landscape`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
