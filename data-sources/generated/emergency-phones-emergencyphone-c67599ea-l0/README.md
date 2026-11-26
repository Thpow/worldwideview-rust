# Emergency Phones — Emergency Phone

WorldWideView Rust data-source package for `arcgis.c67599ead669.l0`.

ArcGIS FeatureServer layer 'EmergencyPhone' from 'Emergency Phones'. In the event of an emergency, students, faculty and staff can reach the campus Public Safety Dispatch Center either by calling 9-1-1 from any landline or cell phone or by using one of the blue light emergency phones which are installed in high traffic areas of campus. These emergency phones connect callers directly to the Dispatch Center, which wil

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c67599ead669443dbbb3a5eaa0e376de
- Service: https://services3.arcgis.com/21H3muniXm83m5hZ/arcgis/rest/services/EmergencyPhones/FeatureServer
- Layer: `EmergencyPhone` (`esriGeometryPoint`)
- Owner: `welchparker`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
