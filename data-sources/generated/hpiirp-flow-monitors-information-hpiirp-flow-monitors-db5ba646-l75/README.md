# Hpiirp Flow Monitors Information — Hpiirp Flow Monitors

WorldWideView Rust data-source package for `arcgis.db5ba646a162.l75`.

ArcGIS FeatureServer layer 'HPIIRP Flow Monitors' from 'HPIIRP Flow Monitors Information'. Project specific flow monitors and sewer install locations - data can be located in RJN Clarity. Note that the fields STATUS and DATE_STATUS for the "HPIIRP Flow Monitor Sewers" feature class are updated on an automated basis daily from the Meter point layer. Do not overwrite these fields or they may be adjusted.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db5ba646a16248ce832d461c01aa4565
- Service: https://services6.arcgis.com/19RTQKFnzBtvFuZW/arcgis/rest/services/HPIIRP_Flow_Monitors_Information/FeatureServer
- Layer: `HPIIRP Flow Monitors` (`esriGeometryPoint`)
- Owner: `sallen_hrsdii`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
