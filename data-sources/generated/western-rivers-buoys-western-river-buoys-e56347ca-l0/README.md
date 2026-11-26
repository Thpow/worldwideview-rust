# Western Rivers Buoys — Western River Buoys

WorldWideView Rust data-source package for `arcgis.e56347ca1d28.l0`.

ArcGIS FeatureServer layer 'Western River Buoys' from 'Western Rivers Buoys'. This layer represents Western River buoys. This is the source dataset from the ATONIS database that is shared with the USACE. These shared data are then used to populate and update the USACE Lateral Buoys layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e56347ca1d284be498d81c6afaed789e
- Service: https://services1.arcgis.com/gHEKbPyUl4JoMXql/arcgis/rest/services/Western_River_Buoys/FeatureServer
- Layer: `Western River Buoys` (`esriGeometryPoint`)
- Owner: `NNlee_SynergyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
