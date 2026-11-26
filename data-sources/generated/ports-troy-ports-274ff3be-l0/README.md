# Ports Troy — ports

WorldWideView Rust data-source package for `arcgis.274ff3be05f8.l0`.

ArcGIS FeatureServer layer 'ports' from 'Ports Troy'. A layer for tracking ports

- ArcGIS item: https://www.arcgis.com/home/item.html?id=274ff3be05f8402eac043275998d1cb4
- Service: https://services6.arcgis.com/CKfqlOgm9mRtodtq/arcgis/rest/services/ports_troy/FeatureServer
- Layer: `ports` (`esriGeometryPoint`)
- Owner: `tjones_esplogistics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
