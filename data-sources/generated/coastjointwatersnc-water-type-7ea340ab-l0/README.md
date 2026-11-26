# Coast Joint Waters NC — Water Type

WorldWideView Rust data-source package for `arcgis.7ea340abffce.l0`.

ArcGIS FeatureServer layer 'Water Type' from 'CoastJointWatersNC'. Descriptive boundaries for NC Coastal and Joint Waters. This includes the June 1, 2013 updates to the rule.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ea340abffce47979ea795a14341b50e
- Service: https://services1.arcgis.com/YfqBAUM5nWR3yhGP/arcgis/rest/services/CoastJointWatersNC/FeatureServer
- Layer: `Water Type` (`esriGeometryPolygon`)
- Owner: `astefano`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
