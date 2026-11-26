# NPS Public Trails — NPS Trails A

WorldWideView Rust data-source package for `arcgis.eaeb1fa6d8d9.l0`.

ArcGIS FeatureServer layer 'NPS_Trails_A' from 'NPS Public Trails'. National Park Service Public Trail Centerlines - This feature class contains lines representing formal and informal trails as well as routes within and across National Park Units. This dataset uses a set of core attributes designed by the NPS enterprise geospatial committee.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eaeb1fa6d8d9467b890eda46057047e0
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/National_Park_Service_Trails/FeatureServer
- Layer: `NPS_Trails_A` (`esriGeometryPolyline`)
- Owner: `egp_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
