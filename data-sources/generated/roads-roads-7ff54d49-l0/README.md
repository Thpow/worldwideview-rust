# Roads (gis valley county 2016)

WorldWideView Rust data-source package for `arcgis.7ff54d49fea0.l0`.

ArcGIS FeatureServer layer 'Roads' from 'Roads'. Feature Service contains all of the roads that Valley County is responsible for maintaining, plus FRTA easements and a few private and USFS roads that are commonly utilized as connectors of County Maintained routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ff54d49fea04a18ba9fe5169fbd8eed
- Service: https://services6.arcgis.com/ikurHvtarxfN6u3u/arcgis/rest/services/Roads_NonCollector/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `gis_valley_county_2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
