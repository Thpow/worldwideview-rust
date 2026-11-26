# North Carolina State and County Boundary Polygons — NC State County Boundary NAD832011

WorldWideView Rust data-source package for `arcgis.972828599480.l0`.

ArcGIS FeatureServer layer 'NC_State_County_Boundary_NAD832011' from 'North Carolina State and County Boundary Polygons'. Vector polygon dataset defining the official boundaries of the counties within North Carolina as well as the boundaries between North Carolina and the states which border North Carolina.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9728285994804c8b9f20ce58bae45899
- Service: https://services1.arcgis.com/YBWrN5qiESVpqi92/arcgis/rest/services/ncgs_state_county_boundary/FeatureServer
- Layer: `NC_State_County_Boundary_NAD832011` (`esriGeometryPolygon`)
- Owner: `watson.ross_NCEM_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
