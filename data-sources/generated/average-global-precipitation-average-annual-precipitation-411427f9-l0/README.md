# Average Global Precipitation — Average Annual Precipitation

WorldWideView Rust data-source package for `arcgis.411427f98196.l0`.

ArcGIS FeatureServer layer 'Average Annual Precipitation' from 'Average Global Precipitation'. This layer shows Earth's mean annual precipitation from 1981-2010. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=411427f9819643f990dbda98d8c84aa5
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Average_Annual_Precipitation/FeatureServer
- Layer: `Average Annual Precipitation` (`esriGeometryPolygon`)
- Owner: `dpisut_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
