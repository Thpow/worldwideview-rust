# Slipways and launch sites

WorldWideView Rust data-source package for `arcgis.257d5a1b6db2.l2`.

ArcGIS FeatureServer layer 'Launch sites' from 'Slipways and launch sites'. Slipway and launch points in the Broads. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=257d5a1b6db24554a3b72d7f80843fe1
- Service: https://services-eu1.arcgis.com/taucBPHvoSa4w2KF/arcgis/rest/services/Slipways_and_launch_sites/FeatureServer
- Layer: `Launch sites` (`esriGeometryPoint`)
- Owner: `broads_viewer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
