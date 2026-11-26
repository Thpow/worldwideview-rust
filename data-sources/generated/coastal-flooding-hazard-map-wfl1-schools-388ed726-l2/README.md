# Coastal Flooding Hazard Map — Schools

WorldWideView Rust data-source package for `arcgis.388ed726dfb6.l2`.

ArcGIS FeatureServer layer 'Schools' from 'Coastal Flooding Hazard Map_WFL1'. This is a map to support the Hazard Mitigation and Resilience Plan created by the Caribbean Green Technology Center to characterize the coastal flooding hazard of the United States Virgin Islands. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=388ed726dfb640588b1d4d9a086d5cab
- Service: https://services1.arcgis.com/s7sf6tjwacbC63i1/arcgis/rest/services/Coastal_Flooding_Hazard_Map_WFL1/FeatureServer
- Layer: `Schools` (`esriGeometryPoint`)
- Owner: `nikita.beck_uvigeocas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
