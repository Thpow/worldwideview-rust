# Storm Facility — STORM Facility MISC

WorldWideView Rust data-source package for `arcgis.4b809e756f4d.l0`.

ArcGIS FeatureServer layer 'STORM_FACILITY_MISC' from 'Storm Facility'. Includes: CLEAN OUT, CLOSE ENDED STUB, DRAINAGE BARRIER, ICE DAM, THRUST BLOCK, TIE TO SANITARY, TRASH COLLECTOR, VALVE, WEIR. For use in the UEP Data Viewer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b809e756f4d4e7ba002233b9ae9cc7e
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Storm_Facility/FeatureServer
- Layer: `STORM_FACILITY_MISC` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
