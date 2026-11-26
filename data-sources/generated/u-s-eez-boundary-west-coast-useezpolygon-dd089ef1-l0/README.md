# U.S. EEZ Boundary - west coast — useezpolygon

WorldWideView Rust data-source package for `arcgis.dd089ef1a427.l0`.

ArcGIS FeatureServer layer 'useezpolygon' from 'U.S. EEZ Boundary - west coast'. Maritime limits and boundaries of the United States. Shapefile includes: 12nm territorial sea, 24nm contiguous zone, 200nm exclusive economic zone, adjacent international boundaries, and the US/Canada international boundary (on land and through the Great Lakes). (Version 4.1, 9/10/2013)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd089ef1a4274b5dbe2f230a6ccdd87f
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/useezpolygon/FeatureServer
- Layer: `useezpolygon` (`esriGeometryPolygon`)
- Owner: `jrudebusch@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
