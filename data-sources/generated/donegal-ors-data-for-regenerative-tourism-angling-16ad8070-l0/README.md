# Donegal ORS Data for Regenerative Tourism — angling

WorldWideView Rust data-source package for `arcgis.16ad80704f76.l0`.

ArcGIS FeatureServer layer 'angling' from 'Donegal ORS Data for Regenerative Tourism'. Donegal ORS data clipped to the extent of Donegal and Stranorlar municipal district boundaries. This is for the Regenerative Tourism Project. Created 1st June 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=16ad80704f764bc0b47ef0e4c8c00fdd
- Service: https://services7.arcgis.com/rVwbcvflURVxkV6s/arcgis/rest/services/Donegal_ORS_Data_for_Regenerative_Tourism/FeatureServer
- Layer: `angling` (`esriGeometryPoint`)
- Owner: `Diane_Crookes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
