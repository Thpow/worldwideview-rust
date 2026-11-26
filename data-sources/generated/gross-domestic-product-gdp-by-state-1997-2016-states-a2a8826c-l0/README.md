# States

WorldWideView Rust data-source package for `arcgis.a2a8826c4ba4.l0`.

ArcGIS FeatureServer layer 'States' from 'Gross Domestic Product (GDP) by state, 1997-2016'. This layer contains annual Gross Domestic Product (GDP) by state in the USA from 1997-2016. The map shows 2016 GDP, by the all industry total, according to the NAICS system. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a2a8826c4ba44f89a684000fe7c05b8c
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/GDP_by_State/FeatureServer
- Layer: `States` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
