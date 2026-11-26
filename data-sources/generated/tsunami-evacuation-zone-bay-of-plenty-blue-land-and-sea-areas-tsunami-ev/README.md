# Tsunami Evacuation Zone Bay of Plenty Blue Land and Sea Areas — Tsunami Evacuation Zone Land

WorldWideView Rust data-source package for `arcgis.295a58ac816d.l1`.

ArcGIS FeatureServer layer 'Tsunami Evacuation Zone Land Only' from 'Tsunami Evacuation Zone Bay of Plenty Blue Land and Sea Areas'. Updated 27/07/2023 for testing in interactive map (https://boprc.maps.arcgis.com/apps/webappbuilder/index.html?id=1cd95d3001604e38a8aaf0681664a9b7) Split into land, estuary and sea area. Based on the previous yellow evacuation zones. Also includes land in CDEM boundary for BOP not in a tsunami evacuation zone as a polygon as of 19/06/2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=295a58ac816d4968a82d758309687f4e
- Service: https://services1.arcgis.com/TWsoAGve3wb3oFHK/arcgis/rest/services/Tsunami_Evacuation_Zone_Bay_of_Plenty_Blue_Land_and_Sea_Areas/FeatureServer
- Layer: `Tsunami Evacuation Zone Land Only` (`esriGeometryPolygon`)
- Owner: `BOPRCPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
