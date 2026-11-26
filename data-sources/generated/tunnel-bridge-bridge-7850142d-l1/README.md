# Tunnel Bridge

WorldWideView Rust data-source package for `arcgis.7850142df8fa.l1`.

ArcGIS FeatureServer layer 'BRIDGE' from 'Tunnel Bridge'. City of Hot Springs

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7850142df8fa47b9ae5d3adaea716c17
- Service: https://services1.arcgis.com/lCwVhIwyitVebu0v/arcgis/rest/services/Tunnel_Bridge/FeatureServer
- Layer: `BRIDGE` (`esriGeometryPoint`)
- Owner: `CHSMAPS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
