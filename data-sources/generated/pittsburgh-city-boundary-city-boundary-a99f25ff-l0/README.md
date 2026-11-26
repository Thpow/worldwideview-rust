# Pittsburgh City Boundary: City_Boundary

WorldWideView Rust data-source package for `arcgis.a99f25fffb7b.l0`.

ArcGIS FeatureServer layer 'City_Boundary' from 'Pittsburgh City Boundary'. City boundary - Based on 2010 Census Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a99f25fffb7b41c8a4adf9ea676a3a0b
- Service: https://services1.arcgis.com/YZCmUqbcsUpOKfj7/arcgis/rest/services/CityBoundary/FeatureServer
- Layer: `City_Boundary` (`esriGeometryPolygon`)
- Owner: `pgh.admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
