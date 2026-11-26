# Australian Tree Crop Map (Polygon Feature Service) - HOST

WorldWideView Rust data-source package for `arcgis.b3933850c5e6.l0`.

ArcGIS FeatureServer layer 'atcm_20261112_polygons' from 'Australian Tree Crop Map (Polygon Feature Service) - HOST'. Map (feature service) of selected commercial horticulture tree crops in Australia, including avocado, banana, citrus, lychee, macadamia, mango, olive* and truffle*. Baseline mapping for cherry, hazelnut and summerfruit is now available. This map is being updated by growing region, last update published 15th May 2026. Please visit www.une.edu.au/web

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3933850c5e6405aa4d7b1866e26d4ce
- Service: https://services5.arcgis.com/3foZbDxfCo9kcPwP/arcgis/rest/services/AARSC_treecrop_polygon/FeatureServer
- Layer: `atcm_20261112_polygons` (`esriGeometryPolygon`)
- Owner: `AARSC_UNE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
