# PR25 HYD HydroData — Monitoring Wells

WorldWideView Rust data-source package for `arcgis.5c5d7b44dbc7.l0`.

ArcGIS FeatureServer layer 'Monitoring Wells' from 'PR25_HYD_HydroData'. Hydrogeological data for Perdaman Urea Project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c5d7b44dbc74c90871c571972ca4f61
- Service: https://services-ap1.arcgis.com/oOhFjgN0cUEZBHqy/arcgis/rest/services/PR25_HYD_HydroData/FeatureServer
- Layer: `Monitoring Wells` (`esriGeometryPoint`)
- Owner: `eva.tan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
