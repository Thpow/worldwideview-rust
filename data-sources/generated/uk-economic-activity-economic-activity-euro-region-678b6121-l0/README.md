# UK Economic Activity — Economic Activity Euro Region

WorldWideView Rust data-source package for `arcgis.678b61217cc7.l0`.

ArcGIS FeatureServer layer 'Economic Activity Euro Region' from 'UK Economic Activity'. Data from the UK Census 2011 showing Economic activity. The data is symbolized based on the percentage of full-time workers living in an area. Re-uploaded 16th July 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=678b61217cc7483b8f5d28eb1204d168
- Service: https://services.arcgis.com/qHLhLQrcvEnxjtPr/arcgis/rest/services/EconActivity_2011/FeatureServer
- Layer: `Economic Activity Euro Region` (`esriGeometryPolygon`)
- Owner: `EsriUKContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
