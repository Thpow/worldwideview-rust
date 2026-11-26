# Trout Stocking Locations in Tennessee — Trout Master Project

WorldWideView Rust data-source package for `arcgis.3ec5c58f99de.l0`.

ArcGIS FeatureServer layer 'Trout_MASTER_Project' from 'Trout Stocking Locations in Tennessee'. This service maps trout stocking locations throughout Tennessee, detailing stocking programs, species, access, and management authorities for statewide fisheries support.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ec5c58f99de4de5951f32b76b462623
- Service: https://services3.arcgis.com/PWXNAH2YKmZY7lBq/arcgis/rest/services/TWRA_Trout_Stocking_Locations/FeatureServer
- Layer: `Trout_MASTER_Project` (`esriGeometryPoint`)
- Owner: `TWRA_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
