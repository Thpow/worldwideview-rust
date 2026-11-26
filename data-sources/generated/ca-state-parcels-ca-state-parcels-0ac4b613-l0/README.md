# CA State Parcels: CA State Parcels

WorldWideView Rust data-source package for `arcgis.0ac4b613e8e2.l0`.

ArcGIS FeatureServer layer 'CA State Parcels' from 'CA State Parcels'. This map will facilitate disclosure to a potential buyer that the property of interest lies within an earthquake fault zone or seismic hazard zone as required by the Alquist-Priolo Earthquake Fault Zoning Act (Public Resources Code, Division 2, Chapter 7.5) and the Seismic Hazards Mapping Act of 1990 (Public Resources Code, Division 2, Chapter 7.8)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ac4b613e8e2444ea749b81e4cd8f248
- Service: https://services2.arcgis.com/zr3KAIbsRSUyARHG/arcgis/rest/services/CA_State_Parcels/FeatureServer
- Layer: `CA State Parcels` (`esriGeometryPolygon`)
- Owner: `gis_cadoc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
