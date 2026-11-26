# R06 FTEM 2018 Final ViewLayer — FTEM Assessments

WorldWideView Rust data-source package for `arcgis.f564cc334fca.l0`.

ArcGIS FeatureServer layer 'FTEM Assessments' from 'R06_FTEM_2018_Final_ViewLayer'. Fuels Treatment Effectiveness Monitoring (FTEM) aggregated data from 2018 field data collection teams. Also includes treatment units that were monitored and 2018 fire perimeters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f564cc334fca473a99232f283d2adc4e
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/R06_FTEM_2018_Final_ViewLayer/FeatureServer
- Layer: `FTEM Assessments` (`esriGeometryPoint`)
- Owner: `USFSRegion06`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
