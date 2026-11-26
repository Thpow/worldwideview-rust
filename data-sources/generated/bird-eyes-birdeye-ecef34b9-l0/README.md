# Bird Eyes — BirdEye

WorldWideView Rust data-source package for `arcgis.ecef34b91e44.l0`.

ArcGIS FeatureServer layer 'BirdEye' from 'Bird Eyes'. City of Peachtree Corners Bird Eye view, collected by drone

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ecef34b91e44424f9cd8e0e0a9c1638f
- Service: https://services3.arcgis.com/jEYjQXUX2JTVoctH/arcgis/rest/services/Bird_Eyes/FeatureServer
- Layer: `BirdEye` (`esriGeometryPoint`)
- Owner: `ltaylor_PeachtreeCorners`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
