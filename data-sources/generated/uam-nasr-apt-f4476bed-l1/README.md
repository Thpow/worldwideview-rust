# UAM NASR — APT

WorldWideView Rust data-source package for `arcgis.f4476beda3cf.l1`.

ArcGIS FeatureServer layer 'APT' from 'UAM NASR'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4476beda3cf42d7b50a1a5e54b1753a
- Service: https://services3.arcgis.com/rKjecbIat1XHvd9J/arcgis/rest/services/UAM_NASR/FeatureServer
- Layer: `APT` (`esriGeometryPoint`)
- Owner: `andrew_winchell`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
