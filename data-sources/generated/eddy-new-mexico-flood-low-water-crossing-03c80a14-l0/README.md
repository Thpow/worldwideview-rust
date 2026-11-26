# Eddy New Mexico Flood — Low Water Crossing

WorldWideView Rust data-source package for `arcgis.03c80a145f0c.l0`.

ArcGIS FeatureServer layer 'Low Water Crossing' from 'Eddy New Mexico Flood'. This web map shows the flood zones, stream gauges, linear water, bridges and low water crossings in Eddy County New Mexico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03c80a145f0c470380cd3bd6d9fd2d55
- Service: https://services1.arcgis.com/4ii5mmz1d3LIlzwY/arcgis/rest/services/Eddy_New_Mexico_Flood/FeatureServer
- Layer: `Low Water Crossing` (`esriGeometryPoint`)
- Owner: `cocarlsbad`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
