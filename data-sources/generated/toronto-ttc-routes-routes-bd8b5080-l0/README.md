# Toronto TTC Routes

WorldWideView Rust data-source package for `arcgis.bd8b508088a2.l0`.

ArcGIS FeatureServer layer 'Routes' from 'Toronto TTC Routes'. Toronto TTC Subway, Metro, Tram, Streetcar, Light rail, and Bus routes. Data accessed November 19th, 2018: https://transitfeeds.com/p/ttc/33.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd8b508088a24c42b54416625f0bf462
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/Toronto_TTC_Routes/FeatureServer
- Layer: `Routes` (`esriGeometryPolyline`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
