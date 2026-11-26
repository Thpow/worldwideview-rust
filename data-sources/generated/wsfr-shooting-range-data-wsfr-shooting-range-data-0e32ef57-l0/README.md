# WSFR Shooting Range Data

WorldWideView Rust data-source package for `arcgis.0e32ef573604.l0`.

ArcGIS FeatureServer layer 'WSFR_Shooting_Range_Data' from 'WSFR Shooting Range Data'. ESRI Feature service showing locations of Wildlife & Sport Fish Restoration Program (WSFR) Supported Shooting Ranges and Archery Ranges across the United States of America. The data represented in this Dashboard is collected and updated from State partners and cooperators. Range Type is defined as: Archery: Only Archery is allowed at the range Fire

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e32ef5736044fb093ed155f481a4f94
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/WSFR_Shooting_Range_Data/FeatureServer
- Layer: `WSFR_Shooting_Range_Data` (`esriGeometryPoint`)
- Owner: `alexander_miller@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
