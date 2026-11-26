# Backcountry Closure Zones

WorldWideView Rust data-source package for `arcgis.4a2f2ac6a771.l0`.

ArcGIS FeatureServer layer 'Closure_Zones' from 'Backcountry_Closure_Zones'. Displays boundary polygons for UDOT's backcountry closure zones during avalanche mitigation work.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a2f2ac6a7714ec7bbda9172aa2ee0b1
- Service: https://services.arcgis.com/pA2nEVnB6tquxgOW/arcgis/rest/services/Backcountry_Closure_Zones/FeatureServer
- Layer: `Closure_Zones` (`esriGeometryPolygon`)
- Owner: `coreyunger@utah.gov_uplan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
