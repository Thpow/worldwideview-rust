# DATCP Restriction Layers Clipped — Mining Shafts

WorldWideView Rust data-source package for `arcgis.7666a1e69a5d.l0`.

ArcGIS FeatureServer layer 'Mining Shafts' from 'DATCP Restriction Layers Clipped'. data source: https://gis-widatcp.opendata.arcgis.com/datasets/b45e2256ba5141e99f12ce39eb657c95/about clipped to the following counties: Pierce, Saint Croix, Polk, Barren, Washburn, Dunn, Burnette

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7666a1e69a5d4738999c70502dedcc57
- Service: https://services3.arcgis.com/JAbsXdSGWSIbVZ41/arcgis/rest/services/DATCP_Restriction_Layers_Clipped/FeatureServer
- Layer: `Mining Shafts` (`esriGeometryPoint`)
- Owner: `agstrategies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
