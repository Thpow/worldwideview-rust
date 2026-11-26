# Debris Ticket Locations: Ticket Locations

WorldWideView Rust data-source package for `arcgis.fb652dddee45.l2`.

ArcGIS FeatureServer layer 'Ticket Locations' from 'Debris Ticket Locations'. Debris Monitoring Ticket Locations for recovery operations in Unincorporated Pinellas County during the aftermath of Hurricanes Helene and Milton, 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb652dddee454f97929d7fe73ec25d12
- Service: https://utility.arcgis.com/usrsvcs/servers/04570384f24e47e5ad0b213b5da169b8/rest/services/2024/RecoveryTrac_DebrisRemovalData_PinellasCnty_HurrHelene_RT2024/FeatureServer
- Layer: `Ticket Locations` (`esriGeometryPoint`)
- Owner: `bcc105092@bcc.pinellas.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
