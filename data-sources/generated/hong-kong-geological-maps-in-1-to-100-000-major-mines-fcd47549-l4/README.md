# Hong Kong Geological Maps in 1 to 100,000 — Major Mines

WorldWideView Rust data-source package for `arcgis.fcd475495f31.l4`.

ArcGIS FeatureServer layer 'Major Mines' from 'Hong Kong Geological Maps in 1 to 100,000'. This layer shows the Geological Maps of Hong Kong in 1: 100000. It is a subset of the geo-referenced data made available by the Civil Engineering and Development Department 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fcd475495f314b97b47a82833311bd86
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/1_100_000_Geological_Map/FeatureServer
- Layer: `Major Mines` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
