# Map1 — antarctic sea ice

WorldWideView Rust data-source package for `arcgis.ac05cf39945c.l0`.

ArcGIS FeatureServer layer 'antarctic_sea_ice_copy' from 'Map1_WFL1'. timeline

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac05cf39945c4cb893105287244ac429
- Service: https://services3.arcgis.com/kfmqp6kwSeDnDKNY/arcgis/rest/services/Map1_WFL1/FeatureServer
- Layer: `antarctic_sea_ice_copy` (`esriGeometryPolygon`)
- Owner: `r_held_cc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
