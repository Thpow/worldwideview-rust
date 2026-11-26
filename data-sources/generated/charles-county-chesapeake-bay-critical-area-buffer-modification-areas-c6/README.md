# Charles County Chesapeake Bay Critical Area — Buffer Modification Areas

WorldWideView Rust data-source package for `arcgis.c6242fd03a9c.l0`.

ArcGIS FeatureServer layer 'Buffer_Modification_Areas' from 'Charles County Chesapeake Bay Critical Area '. This geodatabase contains the remapped critical area boundary and corresponding designations for Charles County MD, which were derived from shoreline and wetlands digitized from aerial imagery and CIR, as approved on September 7, 2023. The remapping of Maryland's Critical Area has been a collaboration of the Critical Area Commission, Maryland Depar

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c6242fd03a9c4e85a6840ec0b99c11ff
- Service: https://services7.arcgis.com/3BMWkdyrt45RNCrq/arcgis/rest/services/Charles_County_Chesapeake_Bay_Critical_Area_/FeatureServer
- Layer: `Buffer_Modification_Areas` (`esriGeometryPolyline`)
- Owner: `gormanglenn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
