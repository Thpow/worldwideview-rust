# Landmarks and Government Buildings — Cemeteries

WorldWideView Rust data-source package for `arcgis.462b08b0811c.l0`.

ArcGIS FeatureServer layer 'Cemeteries' from 'Landmarks and Government Buildings'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Geological Survey, displays Cemeteries, Post Offices, City/Town Halls, Courthouses, State Capitols, State Supreme Courts, The White House, U.S. Capitol, U.S. Supreme Court, Historic Sites/Points of Interest, and National Symbols/Monuments in the U.S. This layer i

- ArcGIS item: https://www.arcgis.com/home/item.html?id=462b08b0811c4a77aa09afc36c4f4b73
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Structures_Landmarks_v1/FeatureServer
- Layer: `Cemeteries` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
