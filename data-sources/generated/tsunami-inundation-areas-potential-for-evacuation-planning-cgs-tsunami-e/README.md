# Tsunami Inundation Areas (Potential) for Evacuation Planning — cgs tsunami evacuationplanning

WorldWideView Rust data-source package for `arcgis.c51a48d574e2.l0`.

ArcGIS FeatureServer layer 'cgs_tsunami_evacuationplanning' from 'Tsunami Inundation Areas (Potential) for Evacuation Planning'. The potential tsunami inundation areas were generated to assist cities and counties in identifying their tsunami hazard. It is intended for local jurisdictional, coastal evacuation planning uses only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c51a48d574e24f7eb6470bf68f1ae08a
- Service: https://services3.arcgis.com/i2dkYWmb4wHvYPda/arcgis/rest/services/tsunami_evacuationplanning/FeatureServer
- Layer: `cgs_tsunami_evacuationplanning` (`esriGeometryPolygon`)
- Owner: `orgData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
