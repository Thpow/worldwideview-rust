# EV Charging Locations PublicView — EV Charging Locations

WorldWideView Rust data-source package for `arcgis.67250b40ab95.l0`.

ArcGIS FeatureServer layer 'EVChargingLocations' from 'EVChargingLocations_PublicView'. Locations of electric vehicle charging stations in San Marcos. Includes publically contracted locations such as ChargePoint and privately owned services such as Tesla.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67250b40ab954584996dcd0580f99914
- Service: https://services1.arcgis.com/Hug9pbs2TYetbCha/arcgis/rest/services/EVChargingLocations_PublicView/FeatureServer
- Layer: `EVChargingLocations` (`esriGeometryPoint`)
- Owner: `GSipes@sanmarcostx.gov_CoSM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
