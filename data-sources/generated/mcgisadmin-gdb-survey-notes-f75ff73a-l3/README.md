# MCGISAdmin_gdb: Survey_Notes

WorldWideView Rust data-source package for `arcgis.f75ff73a3de7.l3`.

ArcGIS FeatureServer layer 'Survey_Notes' from 'MCGISAdmin_gdb'. This Feature Service is the master source of property data, work flow is to reference this Feature Service via Pro to keep data updated as a single source to facilitate the development of the online mapping, Feature Service contains many relationship classes and R.P 5/10/23, file uploaded name MCGISAdmin.gdb

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f75ff73a3de74b49907cd33fbe74f1bb
- Service: https://services5.arcgis.com/CT2Zj7xubqvzu3yJ/arcgis/rest/services/MCGISAdmin_gdb/FeatureServer
- Layer: `Survey_Notes` (`esriGeometryPoint`)
- Owner: `Prentice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
