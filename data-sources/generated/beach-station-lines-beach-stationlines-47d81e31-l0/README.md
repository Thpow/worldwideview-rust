# Beach Station Lines: Beach_StationLines

WorldWideView Rust data-source package for `arcgis.47d81e312f57.l0`.

ArcGIS FeatureServer layer 'Beach_StationLines' from 'Beach Station Lines'. Line features for beach station locations in the Myrtle Beach area. The service supports mapping and reference workflows for local coastal GIS applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47d81e312f5746e2a0a2f981cee606ce
- Service: https://services7.arcgis.com/wooIevDLYznutGEM/arcgis/rest/services/Myrtle_Beach_Station_Lines/FeatureServer
- Layer: `Beach_StationLines` (`esriGeometryPolyline`)
- Owner: `evan.w.cizler_cesac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
