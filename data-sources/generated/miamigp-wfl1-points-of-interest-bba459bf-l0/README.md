# MiamiGP — Points of Interest

WorldWideView Rust data-source package for `arcgis.bba459bff7c4.l0`.

ArcGIS FeatureServer layer 'Points of Interest' from 'MiamiGP_WFL1'. Web Map for Miami GP

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bba459bff7c44227bd983ae0202a258c
- Service: https://services.arcgis.com/mq0BGE5kHpm8mHFz/arcgis/rest/services/MiamiGP_WFL1/FeatureServer
- Layer: `Points of Interest` (`esriGeometryPoint`)
- Owner: `rustydusty90`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
