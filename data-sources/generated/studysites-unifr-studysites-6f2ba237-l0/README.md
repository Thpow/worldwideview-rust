# StudySites UniFR — StudySites

WorldWideView Rust data-source package for `arcgis.6f2ba23723db.l0`.

ArcGIS FeatureServer layer 'StudySites' from 'StudySites_UniFR'. The various study sites of the Geomorphology group concern for the most part active rock glaciers, but also partially frozen talus deposits, ice caves, as well as landslides. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f2ba23723db40cf868778fd41df582b
- Service: https://services1.arcgis.com/IKb64LX6xMARlx1c/arcgis/rest/services/Study_sites_WFL1/FeatureServer
- Layer: `StudySites` (`esriGeometryPoint`)
- Owner: `reynald.delaloye@unifr.ch_Unifr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
