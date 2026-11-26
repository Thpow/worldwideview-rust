# Railroad Tunnels

WorldWideView Rust data-source package for `arcgis.c3ee94c53137.l0`.

ArcGIS FeatureServer layer 'Railroad_Tunnels' from 'Railroad Tunnels'. Represents tunnel segments on the California rail network

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3ee94c531374b1b8d079f10a5115603
- Service: https://services1.arcgis.com/8CpMUd3fdw6aXef7/arcgis/rest/services/Railroad_Tunnels/FeatureServer
- Layer: `Railroad_Tunnels` (`esriGeometryPolyline`)
- Owner: `HQ_DRISI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
