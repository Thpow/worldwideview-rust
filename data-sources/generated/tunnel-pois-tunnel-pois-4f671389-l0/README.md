# Tunnel POIS

WorldWideView Rust data-source package for `arcgis.4f6713896a51.l0`.

ArcGIS FeatureServer layer 'TUNNEL_POIS' from 'TUNNEL_POIS'. Boring Company Tunnel points of interest

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f6713896a51443c91770725eb94b3ba
- Service: https://services1.arcgis.com/F1v0ufATbBQScMtY/arcgis/rest/services/TUNNEL_POIS/FeatureServer
- Layer: `TUNNEL_POIS` (`esriGeometryPoint`)
- Owner: `rdanser_lasvegas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
