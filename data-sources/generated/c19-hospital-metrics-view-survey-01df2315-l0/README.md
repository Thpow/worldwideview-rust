# C19 Hospital Metrics VIEW — survey

WorldWideView Rust data-source package for `arcgis.01df23159584.l0`.

ArcGIS FeatureServer layer 'survey' from 'C19 Hospital Metrics VIEW'. View layer for hospitalization data in Denton County, Texas. Includes data after 7/21/2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01df231595844bbbaddb7efa21ad0b6d
- Service: https://services.arcgis.com/oTsZYNubyv7xK5yP/arcgis/rest/services/C19_Hospital_Metrics_VIEW/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `DentonCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
