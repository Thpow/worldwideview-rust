# Military Flight Tracks

WorldWideView Rust data-source package for `arcgis.49f894d98430.l0`.

ArcGIS FeatureServer layer 'Military Flight Tracks' from 'Military Flight Tracks'. This data set, one of many that are part of the Navy Common Operational Picture, facilitates collaborative planning and enhances situational awareness.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49f894d9843045ab85a4f25f2162d325
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MilitaryFlightTracks/FeatureServer
- Layer: `Military Flight Tracks` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
