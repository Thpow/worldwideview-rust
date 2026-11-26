# WRD WMA Public — Culverts

WorldWideView Rust data-source package for `arcgis.f5fa9e43dabf.l0`.

ArcGIS FeatureServer layer 'Culverts' from 'WRD_WMA_Public'. View of master geodatabase of WMA boundaries and related features for use in publicly available webmaps/apps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5fa9e43dabf4e11977daa78b6698bb7
- Service: https://services6.arcgis.com/9QlSLDqa0P1cHLhu/arcgis/rest/services/WRD_WMA_Public/FeatureServer
- Layer: `Culverts` (`esriGeometryPoint`)
- Owner: `WRD.ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
