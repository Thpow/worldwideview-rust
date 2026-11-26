# Holladay Centerline

WorldWideView Rust data-source package for `arcgis.244880f5cbbd.l0`.

ArcGIS FeatureServer layer 'Holladay_Centerline' from 'Holladay_Centerline'. The centerlines purpose is to support 911 emergency calls processing for law enforcement, fire, and emergency medical dispatching services to citizens during a call for assistance to identify incident location. The centerlines exist because of the cooperation’s of all the cities and the county contributing and editing road information for Salt Lake

- ArcGIS item: https://www.arcgis.com/home/item.html?id=244880f5cbbd4176813ba702c5a3501a
- Service: https://services6.arcgis.com/zYQ9VrABTTAgjneA/arcgis/rest/services/Holladay_Centerline/FeatureServer
- Layer: `Holladay_Centerline` (`esriGeometryPolyline`)
- Owner: `SLCOffice0`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
