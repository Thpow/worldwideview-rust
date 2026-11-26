# County of Nevada Boundary — county boundary

WorldWideView Rust data-source package for `arcgis.f212e487dabf.l0`.

ArcGIS FeatureServer layer 'county_boundary' from 'County of Nevada Boundary'. The county boundary of the Nevada County, California. Derived from dissolving the parcel polygons.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f212e487dabf4f36b525c6771b537ecb
- Service: https://services1.arcgis.com/UvqJJ6GFv4u5BZQj/arcgis/rest/services/county_boundary/FeatureServer
- Layer: `county_boundary` (`esriGeometryPolygon`)
- Owner: `CountyofNevada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
