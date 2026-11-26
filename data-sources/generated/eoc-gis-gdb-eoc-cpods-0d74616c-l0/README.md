# EOC GIS — EOC Cpods

WorldWideView Rust data-source package for `arcgis.0d74616c08b7.l0`.

ArcGIS FeatureServer layer 'EOC_CPODs' from 'EOC_GIS_gdb'. EOC_GIS File Geodatabase uploaded from //BLISS/FGDB; This is for use with the EOC web maps only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d74616c08b741f9899972f6c517f823
- Service: https://services2.arcgis.com/AVso4yDITKsybTJg/arcgis/rest/services/EOC_GIS_gdb/FeatureServer
- Layer: `EOC_CPODs` (`esriGeometryPoint`)
- Owner: `thayes_cofgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
