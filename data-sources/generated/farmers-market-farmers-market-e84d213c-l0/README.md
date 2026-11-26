# Farmers Market

WorldWideView Rust data-source package for `arcgis.e84d213c7e10.l0`.

ArcGIS FeatureServer layer 'Farmers Market' from 'Farmers Market'. Farmers Markets in operation throughout Seattle. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e84d213c7e104a8b8a46b28b36b2cd53
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Farmers_Market/FeatureServer
- Layer: `Farmers Market` (`esriGeometryPoint`)
- Owner: `SeattleData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
