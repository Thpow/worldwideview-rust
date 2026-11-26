# Hazard - Tropical Cyclone - Live - Line - Historical Tropical Cyclone Tracks (NHC/Esri)

WorldWideView Rust data-source package for `arcgis.127b5ad6de9e.l0`.

ArcGIS FeatureServer layer 'Hurricane_Tracks_A' from 'Hazard - Tropical Cyclone - Live - Line - Historical Tropical Cyclone Tracks (NHC/Esri)'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays hurricane tracks from 1842-2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=127b5ad6de9e4f259e02e9b3cb3b07f5
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/IBTrACS_ALL_list_v04r00_lines_1/FeatureServer
- Layer: `Hurricane_Tracks_A` (`esriGeometryPolyline`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
