# Airports (William.Isaacs@dot.state.fl.us fdot)

WorldWideView Rust data-source package for `arcgis.355c51f112b8.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Northern Turnpike Additional Layers 20191210'. MCORES Northern Turnpike Connector Additional Layers (12/10/2019)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=355c51f112b84568a5b577329d500b71
- Service: https://services1.arcgis.com/O1JpcwDW8sjYuddV/arcgis/rest/services/Northern_Turnpike_Additional_Layers_20191210/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `William.Isaacs@dot.state.fl.us_fdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
