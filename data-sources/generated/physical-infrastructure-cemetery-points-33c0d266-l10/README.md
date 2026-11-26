# Physical infrastructure — Cemetery points

WorldWideView Rust data-source package for `arcgis.33c0d26695bc.l10`.

ArcGIS FeatureServer layer 'Cemetery points' from 'Physical infrastructure'. A read only service for layers under Physical Infrastructure Data Theme and represent objects of the built environment (non transport). All layers are in GDA2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33c0d26695bc475d8950faf02e01f249
- Service: https://spatial-gis.information.qld.gov.au/arcgis/rest/services/Structure/PhysicalInfrastructure/FeatureServer
- Layer: `Cemetery points` (`esriGeometryPoint`)
- Owner: `RilipoAGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
