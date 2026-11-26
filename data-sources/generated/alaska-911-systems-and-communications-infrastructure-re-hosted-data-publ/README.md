# Alaska 911 Systems and Communications Infrastructure Re-Hosted Data — Public Safety Answering

WorldWideView Rust data-source package for `arcgis.97cd4f963f9c.l0`.

ArcGIS FeatureServer layer 'Public_Safety_Answering_Points' from 'Alaska 911 Systems and Communications Infrastructure Re-Hosted Data'. Re-Hosted Feature Layers of emergency 911 systems and telecommunications infrastructure to include mobile broadband deployment by technology type and by carrier. Public Safety Answering Points . This is not considered SOA DCRA key data and is likely out-of-date. It was originally compiled by the MatSu Borough and the State was asked to re-host the 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=97cd4f963f9c445db2da4f3ed2505951
- Service: https://maps.commerce.alaska.gov/server/rest/services/Hosted/Alaska_911_Systems_and_Communications_Infrastructure_Map/FeatureServer
- Layer: `Public_Safety_Answering_Points` (`esriGeometryPoint`)
- Owner: `DCRAOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
