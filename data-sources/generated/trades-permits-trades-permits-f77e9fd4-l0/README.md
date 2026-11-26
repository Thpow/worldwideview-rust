# Trades Permits

WorldWideView Rust data-source package for `arcgis.f77e9fd44b7e.l0`.

ArcGIS FeatureServer layer 'Trades Permits' from 'Trades Permits'. Trades permits issued by the City of Detroit BSEED.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f77e9fd44b7e44089b41d3f8161631fa
- Service: https://services2.arcgis.com/qvkbeam7Wirps6zC/arcgis/rest/services/bseed_trades_permits/FeatureServer
- Layer: `Trades Permits` (`esriGeometryPoint`)
- Owner: `topsoil.integration_detroitmi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
