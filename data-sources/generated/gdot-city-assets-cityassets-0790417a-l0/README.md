# GDOT City Assets: CityAssets

WorldWideView Rust data-source package for `arcgis.0790417acbee.l0`.

ArcGIS FeatureServer layer 'CityAssets' from 'GDOT City Assets'. Locations of City-maintained, non-highway snow removal locations that will be added to the interactive snow map. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0790417acbee49188ef41277d72eecf6
- Service: https://services1.arcgis.com/A7KFW0gHh8qBaXk3/arcgis/rest/services/GDOT_City_Assets/FeatureServer
- Layer: `CityAssets` (`esriGeometryPoint`)
- Owner: `20222_greensboro`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
