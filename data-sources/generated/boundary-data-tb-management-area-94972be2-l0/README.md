# Boundary Data — tb management area

WorldWideView Rust data-source package for `arcgis.94972be232d4.l0`.

ArcGIS FeatureServer layer 'tb_management_area' from 'Boundary Data'. Contains current Pest and Disease Management Boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94972be232d44984a4d25ad68c0f4067
- Service: https://services5.arcgis.com/8CoGCJETl5DGK9aR/arcgis/rest/services/Boundary_Data/FeatureServer
- Layer: `tb_management_area` (`esriGeometryPolygon`)
- Owner: `OSPRIGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
