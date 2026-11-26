# Neighborhood Block Watch — Emergency Calls

WorldWideView Rust data-source package for `arcgis.a1a73bbad47f.l0`.

ArcGIS FeatureServer layer 'Emergency Calls' from 'Neighborhood Block Watch_WFL1'. A neighborhood block watch crime map of emergency calls for a number of crime types. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1a73bbad47f490dbecdba9deef3d8d5
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Neighborhood_Block_Watch_WFL1/FeatureServer
- Layer: `Emergency Calls` (`esriGeometryPoint`)
- Owner: `naunar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
