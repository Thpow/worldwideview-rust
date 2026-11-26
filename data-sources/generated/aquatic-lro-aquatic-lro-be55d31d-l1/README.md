# Aquatic LRO

WorldWideView Rust data-source package for `arcgis.be55d31df927.l1`.

ArcGIS FeatureServer layer 'Aquatic_LRO' from 'Aquatic_LRO'. The miscellaneous Aquatic sites monitored by the Logan River Observatory. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be55d31df927409a84c78b14433f53cb
- Service: https://services1.arcgis.com/WTeo28TIuKuIFAJu/arcgis/rest/services/Aquatic_LRO/FeatureServer
- Layer: `Aquatic_LRO` (`esriGeometryPoint`)
- Owner: `abby.bushman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
