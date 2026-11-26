# Vessel Tracking Public — Current Ship Position

WorldWideView Rust data-source package for `arcgis.fb912891d7fc.l1`.

ArcGIS FeatureServer layer 'Current_Ship_Position' from 'Vessel_Tracking_Public'. Current Ship Position

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb912891d7fc417d923750a3b18f8a90
- Service: https://services8.arcgis.com/eQokUDmReWyB8og0/arcgis/rest/services/Vessel_Tracking_Public/FeatureServer
- Layer: `Current_Ship_Position` (`esriGeometryPoint`)
- Owner: `SubTelForum`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
