# Infrastructure — GP and health centres

WorldWideView Rust data-source package for `arcgis.a4382db7484c.l1`.

ArcGIS FeatureServer layer 'GP and health centres' from 'Infrastructure_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4382db7484c49edb86075bcc36d3977
- Service: https://services2.arcgis.com/YtZWu5KOqhjPL08H/arcgis/rest/services/Infrastructure_WFL1/FeatureServer
- Layer: `GP and health centres` (`esriGeometryPoint`)
- Owner: `Sonia.Gallaher@bedford.gov.uk_bedford_borough`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
