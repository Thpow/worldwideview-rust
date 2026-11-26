# Harbor Data — Transient Docks

WorldWideView Rust data-source package for `arcgis.9338d176b1a4.l4`.

ArcGIS FeatureServer layer 'Transient Docks' from 'Harbor Data'. Harbor data is the slip and float information for all harbors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9338d176b1a4446a9fb4df4d2ab6c21c
- Service: https://services7.arcgis.com/EozEvrS4g3SEhtG3/arcgis/rest/services/Harbor_Data/FeatureServer
- Layer: `Transient Docks` (`esriGeometryPoint`)
- Owner: `joshua.houston.cityofsitka`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
