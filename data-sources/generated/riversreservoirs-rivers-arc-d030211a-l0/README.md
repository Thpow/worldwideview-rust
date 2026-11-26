# Rivers Reservoirs — rivers arc

WorldWideView Rust data-source package for `arcgis.d030211abccb.l0`.

ArcGIS FeatureServer layer 'rivers_arc' from 'RiversReservoirs'. Major rivers and reservoirs of Tennessee.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d030211abccb4ceeb03636eb9958fb46
- Service: https://services3.arcgis.com/PWXNAH2YKmZY7lBq/arcgis/rest/services/RiversReservoirs/FeatureServer
- Layer: `rivers_arc` (`esriGeometryPolyline`)
- Owner: `lynnbarrett`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
