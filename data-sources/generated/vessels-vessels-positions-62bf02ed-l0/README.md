# Vessels — Vessels Positions

WorldWideView Rust data-source package for `arcgis.62bf02eda932.l0`.

ArcGIS FeatureServer layer 'Vessels_Positions' from 'Vessels'. Vessels from Marine Traffic APIs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=62bf02eda932499aa0cac911325acaca
- Service: https://services5.arcgis.com/LvSbg3KIWndmoswW/arcgis/rest/services/Vessels/FeatureServer
- Layer: `Vessels_Positions` (`esriGeometryPoint`)
- Owner: `suapegeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
