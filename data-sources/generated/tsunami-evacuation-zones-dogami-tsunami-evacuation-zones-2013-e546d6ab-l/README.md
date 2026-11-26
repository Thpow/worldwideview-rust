# Tsunami Evacuation Zones — Dogami Tsunami Evacuation Zones 2013

WorldWideView Rust data-source package for `arcgis.e546d6ab232a.l0`.

ArcGIS FeatureServer layer 'DOGAMI_Tsunami_Evacuation_Zones_2013' from 'Tsunami Evacuation Zones'. The intent of this digital data release is to provide seamless, statewide tsunami evacuation zones as shown on Oregon Department of Geology and Mineral Industries (DOGAMI) tsunami evacuation brochures.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e546d6ab232a4e39b06d64813f4d8689
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/DOGAMI_Tsunami_Evacuation_Zones_2013/FeatureServer
- Layer: `DOGAMI_Tsunami_Evacuation_Zones_2013` (`esriGeometryPolygon`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
