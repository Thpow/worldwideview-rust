# PARKS - Mooring Buoys

WorldWideView Rust data-source package for `arcgis.6cdb36407ca2.l0`.

ArcGIS FeatureServer layer 'MooringBuoys20231113' from 'PARKS - Mooring Buoys'. Locations, numbers, and condition evaluations of mooring buoys associated with and managed by Washington State Parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6cdb36407ca24eb788fa4c15d2a0d547
- Service: https://services5.arcgis.com/4LKAHwqnBooVDUlX/arcgis/rest/services/Parks_Mooring_Buoys/FeatureServer
- Layer: `MooringBuoys20231113` (`esriGeometryPoint`)
- Owner: `Neil.Lasley@parks.wa.gov_wa_stateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
