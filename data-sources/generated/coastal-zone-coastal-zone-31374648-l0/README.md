# Coastal Zone

WorldWideView Rust data-source package for `arcgis.31374648eaa7.l0`.

ArcGIS FeatureServer layer 'Coastal_Zone' from 'Coastal Zone'. The coastal zone is an area in which the California Coastal Commission plans and regulates the use of land and water. On land the coastal zone varies in width from several hundred feet in highly urbanized areas up to five miles in certain rural areas, and offshore the coastal zone includes a three-mile-wide band of ocean. The coastal zone establish

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31374648eaa7489c9b7d05e6d99d5b8f
- Service: https://services3.arcgis.com/uYrPnJ33AoJIVlaW/arcgis/rest/services/Coastal_Zone/FeatureServer
- Layer: `Coastal_Zone` (`esriGeometryPolyline`)
- Owner: `ScottMeyer_OWP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
