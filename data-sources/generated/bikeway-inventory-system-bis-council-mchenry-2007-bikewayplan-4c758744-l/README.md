# Bikeway Inventory System (BIS) — Council McHenry 2007 BikewayPlan

WorldWideView Rust data-source package for `arcgis.4c75874452ab.l0`.

ArcGIS FeatureServer layer 'Council_McHenry_2007_BikewayPlan' from 'Bikeway Inventory System (BIS)'. This feature layer presents existing, programmed, planned, and future bike facilities in northeastern Illinois.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c75874452ab408092eab69ffca4948a
- Service: https://services5.arcgis.com/LcMXE3TFhi1BSaCY/arcgis/rest/services/Bikeway_Inventory_System/FeatureServer
- Layer: `Council_McHenry_2007_BikewayPlan` (`esriGeometryPolyline`)
- Owner: `gispublisher_CMAPGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
