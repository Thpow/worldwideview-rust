# PADUS Hel Clip Ownership

WorldWideView Rust data-source package for `arcgis.ca4dce5d7c47.l0`.

ArcGIS FeatureServer layer 'PADUS_Hel_Clip_Ownership' from 'PADUS_Hel_Clip_Ownership'. This PAD-US dataset is clipped to the Helene study area (as produced by HiForm and the USFS Southern Research Station), and was pared down to prioritize visualization of Ownership Status and reduce overlap for analytical purposes. This should not be considered an authoritative source, as there may be some missing features and/or ownership data. The

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca4dce5d7c474cb6b0d8c82a036188d6
- Service: https://services3.arcgis.com/17F7m6SrhCakwCcI/arcgis/rest/services/PADUS_Hel_Clip_Ownership/FeatureServer
- Layer: `PADUS_Hel_Clip_Ownership` (`esriGeometryPolygon`)
- Owner: `GIS_CP2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
