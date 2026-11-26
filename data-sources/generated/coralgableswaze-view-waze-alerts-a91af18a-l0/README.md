# Coral Gables Waze view — waze alerts

WorldWideView Rust data-source package for `arcgis.a91af18a5cfb.l0`.

ArcGIS FeatureServer layer 'waze_alerts' from 'CoralGablesWaze_view'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a91af18a5cfb43208ea24dfe8d7b244e
- Service: https://services1.arcgis.com/B4MnusZHL3vmqU3t/arcgis/rest/services/CoralGablesWaze_view/FeatureServer
- Layer: `waze_alerts` (`esriGeometryPoint`)
- Owner: `idsc_UMiami`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
