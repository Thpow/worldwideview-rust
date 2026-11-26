# McPherson Vector Layers — Fracture line (from LiDAR)

WorldWideView Rust data-source package for `arcgis.dca11aadcac6.l1`.

ArcGIS FeatureServer layer 'Fracture line (from LiDAR)' from 'McPherson Vector Layers'. McPherson Vector layers (Release area, fracture line, area of debris).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dca11aadcac64a5dbc3fc7a7ea57cd35
- Service: https://services1.arcgis.com/NIkwK16KnqB4PR1J/arcgis/rest/services/McPherson_Vector_Layers/FeatureServer
- Layer: `Fracture line (from LiDAR)` (`esriGeometryPolyline`)
- Owner: `aubrey.miller_otago`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
