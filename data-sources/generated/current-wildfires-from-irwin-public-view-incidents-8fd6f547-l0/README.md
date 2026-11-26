# Current Wildfires from IRWIN Public View — Incidents

WorldWideView Rust data-source package for `arcgis.8fd6f547e905.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'Current Wildfires from IRWIN Public View'. This feature service represents wildfire incidents currently tracked by WFTIIC and CalOES.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8fd6f547e90540d3bf54d486a3234796
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Current_Wildfires_from_IRWIN_Public_View/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
