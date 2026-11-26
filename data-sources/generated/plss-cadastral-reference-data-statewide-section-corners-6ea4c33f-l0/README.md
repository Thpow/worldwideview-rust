# PLSS Cadastral Reference Data Statewide — Section Corners

WorldWideView Rust data-source package for `arcgis.6ea4c33f440f.l0`.

ArcGIS FeatureServer layer 'Section Corners' from 'PLSS_Cadastral_Reference_Data_STATEWIDE'. Representation of the BLM PLSS cadastral reference data. Data was downloaded in 2017 from navigator.blm.gov for the total extent of the state of South Dakota. Data includes section corners, and township, section, and quarter quarter boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ea4c33f440f4d4d8bd1d85aab71f339
- Service: https://services.arcgis.com/jWPBXspaQsJStWX8/arcgis/rest/services/PLSS_Cadastral_Reference_Data_STATEWIDE/FeatureServer
- Layer: `Section Corners` (`esriGeometryPoint`)
- Owner: `Samantha.Nichols`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
