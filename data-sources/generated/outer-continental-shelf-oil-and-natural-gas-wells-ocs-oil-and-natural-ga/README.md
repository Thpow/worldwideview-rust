# Outer Continental Shelf Oil and Natural Gas Wells — OCS Oil and Natural Gas Wells

WorldWideView Rust data-source package for `arcgis.caa1bf116575.l0`.

ArcGIS FeatureServer layer 'OCS_Oil_and_Natural_Gas_Wells' from 'Outer Continental Shelf Oil and Natural Gas Wells'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the Bureau of Ocean Energy Management, displays oil and natural gas wells found in the United States' federal Outer Continental Shelf waters. This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=caa1bf11657547cc9a1b9d90f41ac405
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/OCS_Oil_and_Natural_Gas_Wells_v1/FeatureServer
- Layer: `OCS_Oil_and_Natural_Gas_Wells` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
