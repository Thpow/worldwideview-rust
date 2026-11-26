# Pedestrian Infrastructure — Pedestrian Bridge Tunnel

WorldWideView Rust data-source package for `arcgis.4f43fb5448bc.l0`.

ArcGIS FeatureServer layer 'Pedestrian_Bridge_Tunnel' from 'Pedestrian Infrastructure'. Pedestrian Bridges, walkways, and tunnels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f43fb5448bc4435a47c99ce480b848e
- Service: https://services5.arcgis.com/1fZoXlzLW6FCIUcE/arcgis/rest/services/Pedestrian_Intrastructure/FeatureServer
- Layer: `Pedestrian_Bridge_Tunnel` (`esriGeometryPolyline`)
- Owner: `rtdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
