# Lopes Rd Landslide Map — Water Vault

WorldWideView Rust data-source package for `arcgis.00517db5dcb6.l0`.

ArcGIS FeatureServer layer 'Water Vault' from 'Lopes Rd Landslide Map_WFL1'. A map of the 3/29/2023 Lopes Rd landslide and preexisting and affected transmission pipes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00517db5dcb648dca8e1ecc1072ae86c
- Service: https://services1.arcgis.com/A14KNJpxNyBTu19J/arcgis/rest/services/Lopes_Rd_Landslide_Map_WFL1/FeatureServer
- Layer: `Water Vault` (`esriGeometryPoint`)
- Owner: `sroybal_Fairfield`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
