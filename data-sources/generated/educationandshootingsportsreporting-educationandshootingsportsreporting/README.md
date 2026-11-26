# Education And Shooting Sports Reporting

WorldWideView Rust data-source package for `arcgis.57b43c6abad9.l59`.

ArcGIS FeatureServer layer 'EducationAndShootingSportsReporting' from 'EducationAndShootingSportsReporting'. This service layer serves as the central data repository for program and activity reporting for Education and Shooting Sports, integrating submissions from both internal AGFC staff (Nature Center and Program activities) and external public participants (End of Year reports). It is backed up daily with each backup being held for 30 days to C:Shared 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57b43c6abad941bea7358b1851f46d85
- Service: https://services.arcgis.com/5bMc8SlGDYGINZr5/arcgis/rest/services/EducationAndShootingSportsReporting/FeatureServer
- Layer: `EducationAndShootingSportsReporting` (`esriGeometryPoint`)
- Owner: `jennifer.wheeler@agfc.ar.gov_AGFC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
