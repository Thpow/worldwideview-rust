# PEMA Eastern Area — PEMA Areas

WorldWideView Rust data-source package for `arcgis.3a57910187e5.l0`.

ArcGIS FeatureServer layer 'PEMA_Areas' from 'PEMA Eastern Area'. PEMA Area Offices work as the field extension of PEMA, coordinating with commonwealth agencies, county and municipal government, volunteers and the private sector to assist in the prevention of, preparedness for, response to and recovery from all types of disasters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a57910187e54dd8860752fafcfa1596
- Service: https://services2.arcgis.com/xtuWQvb2YQnp0z3F/arcgis/rest/services/PEMA_Areas/FeatureServer
- Layer: `PEMA_Areas` (`esriGeometryPolygon`)
- Owner: `pema_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
