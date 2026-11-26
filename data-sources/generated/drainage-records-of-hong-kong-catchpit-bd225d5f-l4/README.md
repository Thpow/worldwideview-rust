# Drainage Records of Hong Kong — Catchpit

WorldWideView Rust data-source package for `arcgis.bd225d5fe787.l4`.

ArcGIS FeatureServer layer 'Catchpit' from 'Drainage Records of Hong Kong'. This layer shows the location of pipes and manholes of Hong Kong.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd225d5fe7874fda818463600a154427
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Drainage_Records/FeatureServer
- Layer: `Catchpit` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
