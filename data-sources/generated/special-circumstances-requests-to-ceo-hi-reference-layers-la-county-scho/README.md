# Special Circumstances Requests to CEO-HI Reference Layers: LA County Schools (CA Department of Education)

WorldWideView Rust data-source package for `arcgis.2eac83563818.l11`.

ArcGIS FeatureServer layer 'LA County Schools (CA Department of Education)' from 'Special Circumstances Requests to CEO-HI Reference Layers'. This hosted feature layer will be used to auto-populate Law Enforcement Station Boundary, Service Planning Area, and Supervisorial District Information in the Los Angeles County Homeless Encampment Automated Request Submission Survey123 Forms.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2eac8356381847c0b56176af7f393934
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/SpecialCircumstancesCEOHIReferenceLayers/FeatureServer
- Layer: `LA County Schools (CA Department of Education)` (`esriGeometryPoint`)
- Owner: `ceohi_hears_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
