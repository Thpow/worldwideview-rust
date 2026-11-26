# GHGMaps — GRACEnet Locations

WorldWideView Rust data-source package for `arcgis.bf7490643557.l0`.

ArcGIS FeatureServer layer 'GRACEnet_Locations' from 'GHGMaps'. GHG Maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf749064355741fc92bd187b525fd18a
- Service: https://services1.arcgis.com/SyUSN23vOoYdfLC8/arcgis/rest/services/GHGMaps/FeatureServer
- Layer: `GRACEnet_Locations` (`esriGeometryPoint`)
- Owner: `ARS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
