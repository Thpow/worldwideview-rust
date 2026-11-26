# VTSV avalanche zone — avybnd

WorldWideView Rust data-source package for `arcgis.260f4ff29439.l0`.

ArcGIS FeatureServer layer 'avybnd' from 'VTSV_avalanche_zone'. Georeferenced zones from VTSV pdf sent from Patrick Nicholson 1/29/2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=260f4ff294394e02b2380d8179df9d3a
- Service: https://services7.arcgis.com/7Oitys6FI8gOlxlr/arcgis/rest/services/VTSV_avalanche_zone/FeatureServer
- Layer: `avybnd` (`esriGeometryPolygon`)
- Owner: `pnicholson_VTSV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
