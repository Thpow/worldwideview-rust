# Tunnels View Public — Tunnels

WorldWideView Rust data-source package for `arcgis.a12f136c4ca4.l0`.

ArcGIS FeatureServer layer 'Tunnels' from 'Tunnels View Public'. A public view dataset containing line locations of tunnels that are owned by or impact on Canal & River Trust land in England and Wales.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a12f136c4ca4420b9af5dbb56a9c8163
- Service: https://services.arcgis.com/DknzyjEEie5tEW0u/arcgis/rest/services/Tunnels_View_Public/FeatureServer
- Layer: `Tunnels` (`esriGeometryPolyline`)
- Owner: `CanalRiverTrust`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
