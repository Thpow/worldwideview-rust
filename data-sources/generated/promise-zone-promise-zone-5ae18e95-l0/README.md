# Promise Zone

WorldWideView Rust data-source package for `arcgis.5ae18e95a4a6.l0`.

ArcGIS FeatureServer layer 'Promise_Zone' from 'Promise Zone'. Promise Zones are high poverty communities where the federal government partners with local leaders to increase economic activity, improve educational opportunities, leverage private investment, reduce violent crime, enhance public health etc...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ae18e95a4a649ae9c603688fdb45d70
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/Promise_Zone/FeatureServer
- Layer: `Promise_Zone` (`esriGeometryPolygon`)
- Owner: `TLCGIS_FL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
