# Combined Statewide Evacuation Layer view for 3D — Combined Statewide Evacuation Layer polygons

WorldWideView Rust data-source package for `arcgis.9be87abf402b.l0`.

ArcGIS FeatureServer layer 'Combined_Statewide_Evacuation_Layer_polygons' from 'Combined Statewide Evacuation Layer view for 3D'. CAL FIRE hosted feature service showing evacuation status levels for the state of California. Information provided in this layer comes from Genasys, Perimeter, county, and local emergency services team, including Fire, Police, and Community Managers. Data are updated every 15 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9be87abf402b40f6bb703f6d7a2b39c5
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Combined_Statewide_Evacuation_Layer_view_for_3D/FeatureServer
- Layer: `Combined_Statewide_Evacuation_Layer_polygons` (`esriGeometryPolygon`)
- Owner: `ITS.GIS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
