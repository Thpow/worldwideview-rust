# Disaster Resource Centers Facilities List — Query to GIS (Internal)

WorldWideView Rust data-source package for `arcgis.9cd66c292b40.l0`.

ArcGIS FeatureServer layer 'Query to GIS (INTERNAL)' from 'Deprecated Disaster_Resource_Centers_Facilities_List'. These are winter warming locations supported by Multnomah County. They are managed as Disaster Resource Centers and can be used for other purposes depending on the activation event. During an activation this data is changing regularly and may not be reflcected in the GIS feaure Service data for short period of time. Also note that some or all count

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9cd66c292b404850bccc7182fb471190
- Service: https://services5.arcgis.com/x7DNZL1YqNQVNykA/arcgis/rest/services/Disaster_Resource_Centers_Facilities_List_Winter/FeatureServer
- Layer: `Query to GIS (INTERNAL)` (`esriGeometryPoint`)
- Owner: `waynec@co.multnomah.or.us_multco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
