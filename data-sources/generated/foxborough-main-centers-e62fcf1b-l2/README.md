# Foxborough — Main Centers

WorldWideView Rust data-source package for `arcgis.e62fcf1b75fa.l2`.

ArcGIS FeatureServer layer 'Main Centers' from 'Foxborough'. MVP

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e62fcf1b75fa47398ab15c519ec17b31
- Service: https://services3.arcgis.com/6AmZcnIGzphMQkpH/arcgis/rest/services/Foxborough/FeatureServer
- Layer: `Main Centers` (`esriGeometryPoint`)
- Owner: `dcook90`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
