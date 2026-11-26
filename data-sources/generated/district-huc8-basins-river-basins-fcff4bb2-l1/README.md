# District HUC8 Basins — River Basins

WorldWideView Rust data-source package for `arcgis.fcff4bb249e2.l1`.

ArcGIS FeatureServer layer 'River Basins' from 'District HUC8 Basins'. These 9 River Basins are Hydrologic Unit Code 8 basins (HUC8 Basins) that overlap the Metropolitan North Georgia Water Planning District Boundary. They are the 9 River Basins of the River Basin Profiles (RBP). The river basins are clipped to the District's boundaries. The intent of defining Hydrologic Units (HU) within the Watershed Boundary Datase

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fcff4bb249e249c3a9162d48334e97fa
- Service: https://services1.arcgis.com/Ug5xGQbHsD8zuZzM/arcgis/rest/services/HUC8Basinscorrectclip/FeatureServer
- Layer: `River Basins` (`esriGeometryPolygon`)
- Owner: `smiller_arc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
