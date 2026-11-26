# Main University Campuses — Sheet1

WorldWideView Rust data-source package for `arcgis.bc040edf05c5.l0`.

ArcGIS FeatureServer layer 'Sheet1' from 'Main University Campuses'. Major colleges & universities in the Washington, DC metro area, including satellite campuses.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc040edf05c54ed48358c3137c807732
- Service: https://services1.arcgis.com/rhbRjMGLG27xt0MH/arcgis/rest/services/DC_Colleges_2/FeatureServer
- Layer: `Sheet1` (`esriGeometryPoint`)
- Owner: `ra_WDCEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
