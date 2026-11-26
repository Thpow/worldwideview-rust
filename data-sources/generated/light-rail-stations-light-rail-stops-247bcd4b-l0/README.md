# Light Rail Stations — Light Rail Stops

WorldWideView Rust data-source package for `arcgis.247bcd4bd250.l0`.

ArcGIS FeatureServer layer 'Light_Rail_Stops' from 'Light Rail Stations'. Sacramento Regional Transit light rail stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=247bcd4bd2504967a13271ed0f749fe4
- Service: https://services6.arcgis.com/YBp5dUuxCMd8W1EI/arcgis/rest/services/Light_Rail_Stops/FeatureServer
- Layer: `Light_Rail_Stops` (`esriGeometryPoint`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
