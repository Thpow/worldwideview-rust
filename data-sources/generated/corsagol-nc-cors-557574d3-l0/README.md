# corsAGOL — NC CORS

WorldWideView Rust data-source package for `arcgis.557574d32e47.l0`.

ArcGIS FeatureServer layer 'NC_CORS' from 'corsAGOL'. NCGC established and maintains the North Carolina Continuously Operating Reference Station (CORS) Network of Global Navigation Satellite System (GNSS) base stations for GPS and GNSS users needing to differentially correct their raw field data. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=557574d32e474a3e91aab4a695c7b350
- Service: https://services1.arcgis.com/YBWrN5qiESVpqi92/arcgis/rest/services/corsAGOL/FeatureServer
- Layer: `NC_CORS` (`esriGeometryPoint`)
- Owner: `watson.ross_NCEM_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
