# Cell Towers (tiptongis00)

WorldWideView Rust data-source package for `arcgis.80c3d7a18cf8.l0`.

ArcGIS FeatureServer layer 'cell_towers' from 'Cell Towers'. Approximate cell tower locations in Tipton County created from resources on the internet and field verification.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80c3d7a18cf8496bae46bc7fb5a570f2
- Service: https://services3.arcgis.com/dpcWjCfPyDdLMs5n/arcgis/rest/services/Cell_Towers/FeatureServer
- Layer: `cell_towers` (`esriGeometryPoint`)
- Owner: `tiptongis00`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
