# Offshore Wind - Export Cable Corridors (Proposed) — Export Cable Corridors

WorldWideView Rust data-source package for `arcgis.0e57fcbb8aaf.l0`.

ArcGIS FeatureServer layer 'Export Cable Corridors' from 'Offshore Wind - Export Cable Corridors (Proposed)'. Export Cables are the electrical cables that will carry electricity from the power generators (wind turbines) to a power substation. These polygons represent the potential area (easement) in which proposed locations of the export cable portions of a wind farm may be installed and are meant to show the area that the developer intends to investigate 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e57fcbb8aaf49c5b8d0944a4ffeef08
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Offshore_Wind-_Proposed_Export_Cable_Corridors/FeatureServer
- Layer: `Export Cable Corridors` (`esriGeometryPolygon`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
