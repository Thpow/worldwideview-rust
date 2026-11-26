# Sandbags View Layer — Sandbag Locations

WorldWideView Rust data-source package for `arcgis.523e6c9d54c5.l1`.

ArcGIS FeatureServer layer 'SandbagLocations' from 'Sandbags View Layer'. Public Works Viewing Map Service for Sandbag Locations, Sandbag Routes, and Sandbag MOT Signs during times of Emergency Operations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=523e6c9d54c544f1814feef1d41b17ae
- Service: https://services1.arcgis.com/t03WDvnSR7gSDOB2/arcgis/rest/services/Sandbags_View_Layer/FeatureServer
- Layer: `SandbagLocations` (`esriGeometryPoint`)
- Owner: `eric.berg@mymanatee.org_manateegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
