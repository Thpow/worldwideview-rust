# MHW Buoys

WorldWideView Rust data-source package for `arcgis.318106abba5f.l0`.

ArcGIS FeatureServer layer 'MHW_Buoys' from 'MHW Buoys'. GCOOS marine heat wave buoys (auto-updated)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=318106abba5f49959633ff59beba68b5
- Service: https://services6.arcgis.com/2DGR1sZBUvcPcd8Z/arcgis/rest/services/MHW_Buoys/FeatureServer
- Layer: `MHW_Buoys` (`esriGeometryPoint`)
- Owner: `pallavi.tummeti`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
