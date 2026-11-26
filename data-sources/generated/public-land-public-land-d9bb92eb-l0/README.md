# Public Land

WorldWideView Rust data-source package for `arcgis.d9bb92eb81ca.l0`.

ArcGIS FeatureServer layer 'Public Land' from 'Public Land'. The USGS Protected Areas Database of the United States (PAD-US) is the nation's inventory of protected areas, including public land and voluntarily provided private protected areas, identified as an A-16 National Geospatial Data Asset in the Cadastre Theme ( https://ngda-cadastre-geoplatform.hub.arcgis.com/ ). The PAD-US is an ongoing project with 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9bb92eb81ca49f38f52a5945419eadf
- Service: https://services9.arcgis.com/bTxCthXEZgbqyHnj/arcgis/rest/services/Public_Land/FeatureServer
- Layer: `Public Land` (`esriGeometryPolygon`)
- Owner: `molly_CDLT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
