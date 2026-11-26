# B.C. Drought Basin Boundaries - Current Year — BC Drought Basins

WorldWideView Rust data-source package for `arcgis.d88e8d0ee713.l22`.

ArcGIS FeatureServer layer 'BC_Drought_Basins' from 'B.C. Drought Basin Boundaries - Current Year'. The current boundaries used to display drought in British Columbia. This dataset only contains the geographic boundaries, for the current drought levels see British Columbia Drought Levels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d88e8d0ee713429485997263551487b8
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/BC_Drought_Basins/FeatureServer
- Layer: `BC_Drought_Basins` (`esriGeometryPolygon`)
- Owner: `EM.Drought`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
