# Incident Count

WorldWideView Rust data-source package for `arcgis.cbee08e6c7a7.l0`.

ArcGIS FeatureServer layer 'Incident Count' from 'Security Incidents Jul 2018_Oct 2023'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbee08e6c7a7465cb92c669e2cbd678a
- Service: https://services8.arcgis.com/1QUuCTzhlRE7cBGT/arcgis/rest/services/Security_Incidents_Jul_2018_Oct_2023/FeatureServer
- Layer: `Incident Count` (`esriGeometryPoint`)
- Owner: `kelly.clark@saclibrary.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
