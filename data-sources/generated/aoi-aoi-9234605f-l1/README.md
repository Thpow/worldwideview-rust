# AOI

WorldWideView Rust data-source package for `arcgis.9234605f78fd.l1`.

ArcGIS FeatureServer layer 'AOI' from 'AOI'. AOI for proposed wind farm

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9234605f78fd4c4ab98735c9689e5e0f
- Service: https://services.arcgis.com/l483wZ43iEK8alrh/arcgis/rest/services/AOI/FeatureServer
- Layer: `AOI` (`esriGeometryPolygon`)
- Owner: `clancywind`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
