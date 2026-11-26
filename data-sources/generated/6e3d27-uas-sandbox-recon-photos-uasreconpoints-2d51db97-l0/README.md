# 6e3d27 - UAS Sandbox Recon Photos — UA Srecon Points

WorldWideView Rust data-source package for `arcgis.2d51db97f6b4.l0`.

ArcGIS FeatureServer layer 'UASreconPoints' from '6e3d27 - UAS Sandbox Recon Photos'. Locations of UAS photos, processed by the UAS Photos to Points tool in the US&R Pro Template. This layer is the sandbox layer and all points and photos in this layer are for training or testing. NO REAL WORLD DATA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d51db97f6b44335bb88581dd76e3d27
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/UAS_Sandbox_Recon_Photos/FeatureServer
- Layer: `UASreconPoints` (`esriGeometryPoint`)
- Owner: `afackler_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
