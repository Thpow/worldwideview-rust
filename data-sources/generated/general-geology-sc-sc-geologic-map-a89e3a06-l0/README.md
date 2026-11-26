# General Geology SC — SC Geologic Map

WorldWideView Rust data-source package for `arcgis.a89e3a066d13.l0`.

ArcGIS FeatureServer layer 'SC Geologic Map' from 'General Geology SC'. This statewide map provides an overview of the geology of South Carolina. It shows simplified geologic units of the state that were created from generalizing more detailed, larger scale information. The descriptions of these units reveal the types of

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a89e3a066d134163aa98ebbeedb895b7
- Service: https://services.arcgis.com/acgZYxoN5Oj8pDLa/arcgis/rest/services/GeologicRegionsAGOL/FeatureServer
- Layer: `SC Geologic Map` (`esriGeometryPolygon`)
- Owner: `Geology_scdnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
