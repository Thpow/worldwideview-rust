# Tsunami Observations: tsunami_observations

WorldWideView Rust data-source package for `arcgis.33d29de9e6c3.l0`.

ArcGIS FeatureServer layer 'tsunami_observations' from 'Tsunami Observations'. A feature layer displaying historical tsunami observations from NCEI's Global Historical Tsunami Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33d29de9e6c34c44ab087d78c15e05d7
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/tsunami_observations/FeatureServer
- Layer: `tsunami_observations` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
