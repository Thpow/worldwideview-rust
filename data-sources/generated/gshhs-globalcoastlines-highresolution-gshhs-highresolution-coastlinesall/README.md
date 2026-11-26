# GSHHS Global Coastlines High Resolution — GSHHS High Resolution Coastlines All

WorldWideView Rust data-source package for `arcgis.8dc4695de928.l0`.

ArcGIS FeatureServer layer 'GSHHS_HighResolution_CoastlinesAll' from 'GSHHS_GlobalCoastlines_HighResolution'. Global Self-consistent, Hierarchical, High-resolution Geography Database (GSHHG) is a high-resolution geography data set, amalgamated from two databases: World Vector Shorelines (WVS) and CIA World Data Bank II (WDBII). The former is the basis for shorelines while the latter is the basis for lakes, although there are instances where differences in 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8dc4695de9284cb1b5ee9219977701bc
- Service: https://services7.arcgis.com/WSiUmUhlFx4CtMBB/arcgis/rest/services/GSHHS_GlobalCoastlines_HighResolution/FeatureServer
- Layer: `GSHHS_HighResolution_CoastlinesAll` (`esriGeometryPolygon`)
- Owner: `mbroddle_NASA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
