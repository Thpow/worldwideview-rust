# Colorado Highway Avalanche Paths — CAIC Avalanche Paths Auth

WorldWideView Rust data-source package for `arcgis.dfb863f741db.l0`.

ArcGIS FeatureServer layer 'CAIC_Avalanche_Paths_Auth' from 'Colorado Highway Avalanche Paths'. These are known/mapped avalanche paths along CDOT-managed road corridors in Colorado. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfb863f741db4a9eada18e0881cd2c8f
- Service: https://services3.arcgis.com/8qvQwgoMDmNYx8L0/arcgis/rest/services/Colorado_Highway_Avalanche_Paths/FeatureServer
- Layer: `CAIC_Avalanche_Paths_Auth` (`esriGeometryPolygon`)
- Owner: `mike.cooperstein_CAIC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
