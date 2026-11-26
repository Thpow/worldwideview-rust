# March 2016 Tornadoes — Damage Points

WorldWideView Rust data-source package for `arcgis.da68f6f97954.l0`.

ArcGIS FeatureServer layer 'Damage Points' from 'March 2016 Tornadoes'. On March 15, 2016 two tornados touch downed causing damage in Peoria County, Illinois.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da68f6f979544927bccfff2439fa2ece
- Service: https://services.arcgis.com/iPiPjILCMYxPZWTc/arcgis/rest/services/March2016Tornadoes/FeatureServer
- Layer: `Damage Points` (`esriGeometryPoint`)
- Owner: `GISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
