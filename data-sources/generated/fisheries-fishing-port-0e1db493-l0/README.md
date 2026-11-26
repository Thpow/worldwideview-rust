# Fisheries — Fishing Port

WorldWideView Rust data-source package for `arcgis.0e1db4935030.l0`.

ArcGIS FeatureServer layer 'Fishing Port' from 'Fisheries'. Data provided by the Marine Institute, and may also incorporate data from other agencies and bodies. National Marine Planning Framework, web service for Chapter 16, Fisheries Layers (vector only; the other 8 x fishing effort raster tile layers are separate)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e1db49350304b1ca681e5f8db520c06
- Service: https://services-eu1.arcgis.com/jD89j6JX786MpRBU/arcgis/rest/services/Fisheries/FeatureServer
- Layer: `Fishing Port` (`esriGeometryPoint`)
- Owner: `marineplanningadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
