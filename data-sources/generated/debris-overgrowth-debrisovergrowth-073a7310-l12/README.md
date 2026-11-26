# Debris Overgrowth

WorldWideView Rust data-source package for `arcgis.073a7310902a.l12`.

ArcGIS FeatureServer layer 'DebrisOvergrowth' from 'Debris Overgrowth'. This map shows the non emergency calls the receives when debris starts to pile up in the neighborhood of Spring Hill - City View in Pittsburg. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=073a7310902a42aa9322993212a5cf47
- Service: https://services3.arcgis.com/NaFf4UaPo3IgQXqn/arcgis/rest/services/Debris_Overgrowth/FeatureServer
- Layer: `DebrisOvergrowth` (`esriGeometryPoint`)
- Owner: `kevinalanis_pomona`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
