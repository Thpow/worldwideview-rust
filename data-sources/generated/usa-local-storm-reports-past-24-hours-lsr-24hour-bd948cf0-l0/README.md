# USA Local Storm Reports – Past 24 Hours — lsr 24hour

WorldWideView Rust data-source package for `arcgis.bd948cf072ff.l0`.

ArcGIS FeatureServer layer 'lsr_24hour' from 'USA Local Storm Reports – Past 24 Hours'. National Weather Service Local Storm Reports from the past 24 Hours. Data is updated every 30 minutes. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd948cf072ff477f97b6c6ea1d9e126e
- Service: https://services1.arcgis.com/2iUE8l8JKrP2tygQ/arcgis/rest/services/lsr_24hour/FeatureServer
- Layer: `lsr_24hour` (`esriGeometryPoint`)
- Owner: `rbagby_gema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
