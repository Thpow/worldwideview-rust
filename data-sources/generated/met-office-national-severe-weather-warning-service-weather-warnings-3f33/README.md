# Met Office National Severe Weather Warning Service — Weather Warnings (MetOffice DataFlow)

WorldWideView Rust data-source package for `arcgis.3f33c180f82a.l0`.

ArcGIS FeatureServer layer 'Weather_Warnings' from 'Met Office National Severe Weather Warning Service'. National Severe Weather Warning Service Data. Shows current and upcoming risks of UK hazardous weather conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f33c180f82a460ebc6f241d68841cd7
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Met_Office_National_Severe_Weather_Warning_Service_Live/FeatureServer
- Layer: `Weather_Warnings` (`esriGeometryPolygon`)
- Owner: `MetOffice_DataFlow`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
