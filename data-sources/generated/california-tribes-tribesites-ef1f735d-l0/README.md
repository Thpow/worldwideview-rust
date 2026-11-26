# California Tribes — TribeSites

WorldWideView Rust data-source package for `arcgis.ef1f735d85d8.l0`.

ArcGIS FeatureServer layer 'TribeSites' from 'California Tribes'. A component of the California Wildfire Smoke and Air Pollution Health Burden Mapping Dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef1f735d85d84a288361b3d62499bc31
- Service: https://services3.arcgis.com/fdvHcZVgB2QSRNkL/arcgis/rest/services/TribeSites/FeatureServer
- Layer: `TribeSites` (`esriGeometryPoint`)
- Owner: `Thomas.Hayashi@cdph.ca.gov_CDPHDATA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
