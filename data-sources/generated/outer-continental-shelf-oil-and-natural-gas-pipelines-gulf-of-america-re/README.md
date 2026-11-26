# Outer Continental Shelf Oil and Natural Gas Pipelines - Gulf of America Region — OCS Oil Gas

WorldWideView Rust data-source package for `arcgis.d09356f9ecbe.l0`.

ArcGIS FeatureServer layer 'OCS_Oil_Gas_Pipelines' from 'Outer Continental Shelf Oil and Natural Gas Pipelines - Gulf of America Region'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the Bureau of Safety and Environmental Enforcement, displays oil and natural gas pipelines in the Gulf of America Region's Outer Continental Shelf waters. This layer is checked weekly for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d09356f9ecbe40b1ba9de7a820733746
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Oil_And_Natural_Gas_Pipelines_Gulf_2024Q4/FeatureServer
- Layer: `OCS_Oil_Gas_Pipelines` (`esriGeometryPolyline`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
