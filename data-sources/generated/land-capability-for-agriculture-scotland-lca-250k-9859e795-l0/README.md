# Land Capability for Agriculture (Scotland) — LCA 250K

WorldWideView Rust data-source package for `arcgis.9859e7958a6b.l0`.

ArcGIS FeatureServer layer 'LCA_250K' from 'Land Capability for Agriculture (Scotland)'. The National scale land capability for agriculture map provides information on the types of crops that may be grown in different areas dependent on environmental and soil characteristics. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9859e7958a6b4262a64a83253e9b6197
- Service: https://services3.arcgis.com/Bb8lfThdhugyc4G3/arcgis/rest/services/Land_Capability_for_Agriculture/FeatureServer
- Layer: `LCA_250K` (`esriGeometryPolygon`)
- Owner: `cabauser@theriverstrust`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
