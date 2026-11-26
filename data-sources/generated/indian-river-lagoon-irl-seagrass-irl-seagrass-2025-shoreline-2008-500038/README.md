# Indian River Lagoon (IRL) Seagrass

WorldWideView Rust data-source package for `arcgis.50003891254a.l25`.

ArcGIS FeatureServer layer 'IRL Seagrass 2025, Shoreline 2008' from 'Indian River Lagoon (IRL) Seagrass'. Wetlands seagrass geospatial content of the St Johns River Water Management District (SJRWMD).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50003891254a4f40877a4928a9cb2603
- Service: https://services.arcgis.com/s8wtJX9suxFen6TA/arcgis/rest/services/OpenData_Wetlands_Seagrass/FeatureServer
- Layer: `IRL Seagrass 2025, Shoreline 2008` (`esriGeometryPolygon`)
- Owner: `SJRWMDGeospatialSolutions`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
