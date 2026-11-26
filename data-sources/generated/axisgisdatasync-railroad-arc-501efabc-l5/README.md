# Axis GIS Data Sync — railroad arc

WorldWideView Rust data-source package for `arcgis.501efabc85cb.l5`.

ArcGIS FeatureServer layer 'railroad_arc' from 'AxisGISDataSync'. Parcels with AxisGIS derived attributes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=501efabc85cb44868c7331c4143321ce
- Service: https://services7.arcgis.com/tx9Uvjgzus1Kx8xQ/arcgis/rest/services/AxisGISDataSync/FeatureServer
- Layer: `railroad_arc` (`esriGeometryPolyline`)
- Owner: `CAI_Fitchburgma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
