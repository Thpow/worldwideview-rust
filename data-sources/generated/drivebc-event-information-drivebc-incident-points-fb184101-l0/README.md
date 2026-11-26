# DriveBC Event Information — DriveBC Incident Points

WorldWideView Rust data-source package for `arcgis.fb184101bc49.l0`.

ArcGIS FeatureServer layer 'DriveBC_Incident_Points' from 'DriveBC Event Information'. Live DriveBC events converted from DriveBC API KML - updated every 30mins. This is a reference layer to: https://catalogue.data.gov.bc.ca/dataset/drivebc

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb184101bc494a3db74ad51348c41862
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/DriveBC_Event_Information/FeatureServer
- Layer: `DriveBC_Incident_Points` (`esriGeometryPoint`)
- Owner: `EMBC_Support`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
