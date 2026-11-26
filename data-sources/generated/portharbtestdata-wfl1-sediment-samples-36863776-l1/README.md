# Port Harb Test Data — Sediment Samples

WorldWideView Rust data-source package for `arcgis.36863776667a.l1`.

ArcGIS FeatureServer layer 'Sediment Samples' from 'PortHarbTestData_WFL1'. Locations of sediment samples where contaminants have been 'flagged' as being above a minimum detect limit.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36863776667a403a9624494d56118e38
- Service: https://services3.arcgis.com/sJjYjtMIvBpP3wGE/arcgis/rest/services/PortHarbTestData_WFL1/FeatureServer
- Layer: `Sediment Samples` (`esriGeometryPoint`)
- Owner: `JLMarsh64`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
